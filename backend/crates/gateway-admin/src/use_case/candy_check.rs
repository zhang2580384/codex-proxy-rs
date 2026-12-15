//! 账号糖果检测的设置、周期执行与管理操作

use std::{collections::BTreeMap, sync::Arc, time::Duration};

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use futures::{StreamExt as _, stream};

use gateway_core::{
    account::ProviderAccountId,
    engine::probe::{AccountProbe, AccountProbeRequest, AccountProbeTarget},
    routing::UpstreamModelId,
};

use crate::{
    model::{
        AdminError, MutationActor, MutationContext,
        accounts::BatchUpdateAccounts,
        candy_check::{
            CANDY_CHECK_PROMPT, CandyCheckAccount, CandyCheckOutcome, CandyCheckSettings,
            CandyCheckState, CandyCheckStatus, candy_answer_passes, candy_answer_preview,
        },
    },
    ports::{provider::ProviderAdminRegistry, store::AccountStore},
    use_case::accounts::AccountsService,
};

use super::error::{map_provider_error, map_store_error};

const MANUAL_CHECK_LIMIT: usize = 50;
const ERROR_MESSAGE_LIMIT: usize = 300;

/// 管理端与后台任务共用的糖果检测服务
#[async_trait]
pub trait CandyCheckService: Send + Sync {
    async fn settings(&self) -> Result<CandyCheckSettings, AdminError>;

    async fn update_settings(
        &self,
        context: &MutationContext,
        settings: CandyCheckSettings,
    ) -> Result<CandyCheckSettings, AdminError>;

    async fn states(&self) -> Result<Vec<CandyCheckState>, AdminError>;

    async fn set_enabled(
        &self,
        context: &MutationContext,
        account_ids: Vec<ProviderAccountId>,
        enabled: bool,
    ) -> Result<Vec<CandyCheckState>, AdminError>;

    /// 立即检测指定账号，返回每个账号的最新状态
    async fn run_now(
        &self,
        context: &MutationContext,
        account_ids: Vec<ProviderAccountId>,
    ) -> Result<Vec<CandyCheckOutcome>, AdminError>;

    /// 后台周期执行到期检测
    async fn run_due(&self) -> Result<(), AdminError>;
}

pub struct DefaultCandyCheckService {
    accounts: Arc<dyn AccountStore>,
    providers: ProviderAdminRegistry,
    probe: Arc<dyn AccountProbe>,
    account_service: Arc<dyn AccountsService>,
}

impl DefaultCandyCheckService {
    #[must_use]
    pub fn new(
        accounts: Arc<dyn AccountStore>,
        providers: ProviderAdminRegistry,
        probe: Arc<dyn AccountProbe>,
        account_service: Arc<dyn AccountsService>,
    ) -> Self {
        Self {
            accounts,
            providers,
            probe,
            account_service,
        }
    }

    async fn load_settings(&self) -> Result<CandyCheckSettings, AdminError> {
        let settings = self
            .accounts
            .load_candy_check_settings()
            .await
            .map_err(|error| map_store_error(error, "candy check settings"))?
            .unwrap_or_default();
        settings
            .validate()
            .map_err(|field| AdminError::invalid(format!("糖果检测设置字段不合法：{field}")))?;
        Ok(settings)
    }

    async fn load_states(&self) -> Result<Vec<CandyCheckState>, AdminError> {
        self.accounts
            .load_candy_check_states()
            .await
            .map_err(|error| map_store_error(error, "candy check states"))
    }

    async fn load_state_map(&self) -> Result<BTreeMap<String, CandyCheckState>, AdminError> {
        Ok(self
            .load_states()
            .await?
            .into_iter()
            .map(|state| (state.account_id.clone(), state))
            .collect())
    }

    async fn load_accounts(&self) -> Result<Vec<CandyCheckAccount>, AdminError> {
        self.accounts
            .list_candy_check_accounts()
            .await
            .map_err(|error| map_store_error(error, "candy check accounts"))
    }

    /// 只允许糖果检测修改由本功能暂停的调度状态
    async fn set_account_enabled(
        &self,
        context: &MutationContext,
        account_id: &str,
        enabled: bool,
    ) -> Result<(), AdminError> {
        self.account_service
            .batch_update(
                context,
                BatchUpdateAccounts {
                    quota_settings: None,
                    auto_use_quota_credits: None,
                    account_ids: vec![account_id.to_owned()],
                    enabled: Some(enabled),
                    concurrency_limit: None,
                    weight: None,
                    model_access: None,
                    group_ids: None,
                    outbound_proxy: None,
                },
            )
            .await
            .map(|_| ())
    }

    async fn run_jobs(
        &self,
        context: &MutationContext,
        settings: &CandyCheckSettings,
        jobs: Vec<(CandyCheckAccount, Option<CandyCheckState>)>,
    ) -> Vec<Result<CandyCheckOutcome, AdminError>> {
        let concurrency = usize::try_from(settings.max_concurrency).unwrap_or(1).max(1);
        stream::iter(jobs)
            .map(|(account, previous)| async move {
                self.check_account(context, settings, &account, previous).await
            })
            .buffer_unordered(concurrency)
            .collect()
            .await
    }

    async fn check_account(
        &self,
        context: &MutationContext,
        settings: &CandyCheckSettings,
        account: &CandyCheckAccount,
        previous: Option<CandyCheckState>,
    ) -> Result<CandyCheckOutcome, AdminError> {
        let now = Utc::now();
        let account_id = ProviderAccountId::new(account.account_id.clone())
            .map_err(|_| AdminError::invalid("服务商账号 ID 不合法"))?;
        let model = UpstreamModelId::new(settings.model.clone())
            .map_err(|_| AdminError::invalid("糖果检测模型不合法"))?;
        let provider = self
            .providers
            .require(&account.provider_kind)
            .map_err(|error| map_provider_error(error, "candy check provider"))?;
        let operation = provider
            .candy_check_operation(&model, CANDY_CHECK_PROMPT, &settings.reasoning_effort)
            .await
            .map_err(|error| map_provider_error(error, "candy check operation"))?;
        let timeout = Duration::from_secs(u64::from(settings.request_timeout_seconds));
        let outcome = tokio::time::timeout(
            timeout,
            self.probe.probe(
                AccountProbeRequest {
                    target: AccountProbeTarget::CandyCheck(account_id),
                    provider_kind: account.provider_kind.clone(),
                    upstream_model: model,
                    operation,
                },
                None,
            ),
        )
        .await;

        let mut state = previous.unwrap_or_else(|| {
            CandyCheckState::new(account.account_id.clone(), settings.default_enabled, now)
        });
        state.last_checked_at = Some(now);
        state.updated_at = now;

        let passed = match outcome {
            Err(_) => {
                self.apply_error(
                    context,
                    &mut state,
                    settings,
                    account,
                    "糖果检测请求超时",
                    None,
                    now,
                )
                .await?;
                false
            }
            Ok(Err(error)) => {
                let status = error.upstream_response().map(|response| response.status());
                let message = error.client_message().to_owned();
                self.apply_error(
                    context,
                    &mut state,
                    settings,
                    account,
                    &message,
                    status,
                    now,
                )
                .await?;
                false
            }
            Ok(Ok(result)) => {
                let answer = result.text.join("");
                if candy_answer_passes(&answer) {
                    state.status = CandyCheckStatus::Passed;
                    state.last_passed_at = Some(now);
                    state.last_answer = Some(candy_answer_preview(&answer));
                    state.last_error = None;
                    state.stop_reason = None;
                    state.consecutive_wrong_answers = 0;
                    state.consecutive_request_errors = 0;
                    state.consecutive_401 = 0;
                    state.consecutive_429 = 0;
                    state.next_check_at =
                        Some(now + chrono::Duration::minutes(i64::from(settings.interval_minutes)));
                    if state.paused_scheduling && settings.resume_on_pass {
                        self.set_account_enabled(context, &account.account_id, true)
                            .await?;
                        state.paused_scheduling = false;
                    }
                    true
                } else {
                    state.status = CandyCheckStatus::Failed;
                    state.last_answer = Some(candy_answer_preview(&answer));
                    state.last_error = None;
                    state.consecutive_wrong_answers =
                        state.consecutive_wrong_answers.saturating_add(1);
                    state.consecutive_request_errors = 0;
                    state.consecutive_401 = 0;
                    state.consecutive_429 = 0;
                    state.next_check_at = Some(
                        now + chrono::Duration::seconds(i64::from(
                            settings.wrong_answer_retry_seconds,
                        )),
                    );
                    if settings.pause_on_wrong_answer
                        && state.consecutive_wrong_answers >= settings.wrong_answer_threshold
                        && !state.paused_scheduling
                    {
                        self.set_account_enabled(context, &account.account_id, false)
                            .await?;
                        state.paused_scheduling = true;
                    }
                    false
                }
            }
        };

        self.accounts
            .save_candy_check_state(&state)
            .await
            .map_err(|error| map_store_error(error, "candy check state"))?;
        Ok(CandyCheckOutcome {
            account_id: state.account_id.clone(),
            state,
            passed,
        })
    }

    #[expect(
        clippy::too_many_arguments,
        reason = "错误处置同时需要账号状态、设置与原始上游事实"
    )]
    async fn apply_error(
        &self,
        context: &MutationContext,
        state: &mut CandyCheckState,
        settings: &CandyCheckSettings,
        account: &CandyCheckAccount,
        message: &str,
        upstream_status: Option<u16>,
        now: DateTime<Utc>,
    ) -> Result<(), AdminError> {
        let unauthorized = upstream_status == Some(401);
        let rate_limited = upstream_status == Some(429);
        state.last_error = Some(message.chars().take(ERROR_MESSAGE_LIMIT).collect());
        state.last_answer = None;
        state.consecutive_request_errors = state.consecutive_request_errors.saturating_add(1);
        state.consecutive_wrong_answers = 0;
        state.consecutive_401 = if unauthorized {
            state.consecutive_401.saturating_add(1)
        } else {
            0
        };
        state.consecutive_429 = if rate_limited {
            state.consecutive_429.saturating_add(1)
        } else {
            0
        };
        state.status = if unauthorized {
            CandyCheckStatus::Unauthorized
        } else if rate_limited {
            CandyCheckStatus::RateLimited
        } else {
            CandyCheckStatus::Error
        };
        let mut next_seconds = settings.request_error_retry_seconds;
        if unauthorized {
            if settings.stop_on_unauthorized && state.consecutive_401 >= 2 {
                state.enabled = false;
                state.stop_reason = Some("unauthorized".to_owned());
            }
        } else if rate_limited {
            if settings.pause_on_rate_limit {
                next_seconds = settings.rate_limit_cooldown_minutes.saturating_mul(60);
            }
            if settings.pause_on_consecutive_429
                && state.consecutive_429 >= 2
                && !state.paused_scheduling
            {
                self.set_account_enabled(context, &account.account_id, false)
                    .await?;
                state.paused_scheduling = true;
            }
        }
        if settings.pause_on_request_error
            && state.consecutive_request_errors >= settings.request_error_threshold
            && !state.paused_scheduling
            && state.enabled
        {
            self.set_account_enabled(context, &account.account_id, false)
                .await?;
            state.paused_scheduling = true;
        }
        state.next_check_at = Some(now + chrono::Duration::seconds(i64::from(next_seconds)));
        Ok(())
    }

    async fn run_due_checks(&self) -> Result<(), AdminError> {
        let settings = self.load_settings().await?;
        let accounts = self.load_accounts().await?;
        let states = self.load_state_map().await?;
        let now = Utc::now();
        let context = MutationContext {
            actor: MutationActor::System,
            request_id: "account-candy-check".to_owned(),
        };
        let mut jobs = Vec::new();
        for account in accounts {
            let state = states.get(&account.account_id);
            let enabled = state.map_or(settings.default_enabled, |state| state.enabled);
            if !enabled {
                continue;
            }
            // 管理员停用的账号不自动检测，糖果检测暂停的账号继续复检以便自动恢复
            if !account.enabled && !state.is_some_and(|state| state.paused_scheduling) {
                continue;
            }
            if state
                .and_then(|state| state.next_check_at)
                .is_some_and(|next| next > now)
            {
                continue;
            }
            jobs.push((account, state.cloned()));
        }
        if jobs.is_empty() {
            return Ok(());
        }
        for result in self.run_jobs(&context, &settings, jobs).await {
            if let Err(error) = result {
                tracing::warn!(error = %error, "糖果检测执行失败");
            }
        }
        Ok(())
    }
}

#[async_trait]
impl CandyCheckService for DefaultCandyCheckService {
    async fn settings(&self) -> Result<CandyCheckSettings, AdminError> {
        self.load_settings().await
    }

    async fn update_settings(
        &self,
        _context: &MutationContext,
        settings: CandyCheckSettings,
    ) -> Result<CandyCheckSettings, AdminError> {
        settings
            .validate()
            .map_err(|field| AdminError::invalid(format!("糖果检测设置字段不合法：{field}")))?;
        self.accounts
            .save_candy_check_settings(&settings)
            .await
            .map_err(|error| map_store_error(error, "candy check settings"))?;
        Ok(settings)
    }

    async fn states(&self) -> Result<Vec<CandyCheckState>, AdminError> {
        self.load_states().await
    }

    async fn set_enabled(
        &self,
        _context: &MutationContext,
        account_ids: Vec<ProviderAccountId>,
        enabled: bool,
    ) -> Result<Vec<CandyCheckState>, AdminError> {
        if account_ids.is_empty() || account_ids.len() > MANUAL_CHECK_LIMIT {
            return Err(AdminError::invalid("账号数量必须在 1 到 50 之间"));
        }
        let settings = self.load_settings().await?;
        let accounts = self.load_accounts().await?;
        let mut states = self.load_state_map().await?;
        let now = Utc::now();
        let mut updated = Vec::new();
        for account_id in account_ids {
            let account = accounts
                .iter()
                .find(|account| account.account_id == account_id.as_str())
                .ok_or_else(|| AdminError::not_found("仅支持 OpenAI 账号的糖果检测"))?;
            let state = states
                .entry(account_id.as_str().to_owned())
                .or_insert_with(|| {
                    CandyCheckState::new(
                        account.account_id.clone(),
                        settings.default_enabled,
                        now,
                    )
                });
            state.enabled = enabled;
            state.updated_at = now;
            if enabled {
                state.stop_reason = None;
                state.next_check_at = None;
            }
            self.accounts
                .save_candy_check_state(state)
                .await
                .map_err(|error| map_store_error(error, "candy check state"))?;
            updated.push(state.clone());
        }
        Ok(updated)
    }

    async fn run_now(
        &self,
        context: &MutationContext,
        account_ids: Vec<ProviderAccountId>,
    ) -> Result<Vec<CandyCheckOutcome>, AdminError> {
        if account_ids.is_empty() || account_ids.len() > MANUAL_CHECK_LIMIT {
            return Err(AdminError::invalid("账号数量必须在 1 到 50 之间"));
        }
        let settings = self.load_settings().await?;
        let accounts = self.load_accounts().await?;
        let states = self.load_state_map().await?;
        let mut jobs = Vec::with_capacity(account_ids.len());
        for account_id in &account_ids {
            let account = accounts
                .iter()
                .find(|account| account.account_id == account_id.as_str())
                .ok_or_else(|| AdminError::not_found("仅支持 OpenAI 账号的糖果检测"))?;
            jobs.push((account.clone(), states.get(account_id.as_str()).cloned()));
        }
        self.run_jobs(context, &settings, jobs)
            .await
            .into_iter()
            .collect()
    }

    async fn run_due(&self) -> Result<(), AdminError> {
        self.run_due_checks().await
    }
}
