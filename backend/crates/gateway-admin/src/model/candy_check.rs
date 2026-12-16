//! 账号糖果检测的设置、逐账号状态与判定规则

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use gateway_core::routing::ProviderKind;

use super::Revision;

/// 发送给 OpenAI 账号的糖果题；回答包含期望数字即通过
pub const CANDY_CHECK_PROMPT: &str = "在一个黑色的袋子里放有三种口味的糖果，每种糖果有两种不同的形状（圆形和五角星形，不同的形状靠手感可以分辨）。现已知不同口味的糖和不同形状的数量统计如下表。参赛者需要在活动前决定摸出的糖果数目，那么，最少取出多少个糖果才能保证手中同时拥有不同形状的苹果味和桃子味的糖？（同时手中有圆形苹果味匹配五角星桃子味糖果，或者有圆形桃子味匹配五角星苹果味糖果都满足要求）\n苹果味 桃子味 西瓜味\n圆形 7 9 8\n五角星形 7 6 4";

/// 通过糖果检测时回答需要包含的数字
pub const CANDY_CHECK_EXPECTED_ANSWER: &str = "21";

/// 逐账号状态中保留的回答预览长度上限
pub const CANDY_CHECK_ANSWER_PREVIEW_LIMIT: usize = 1000;

/// 逐账号状态中保留的最近检测结果数量
pub const CANDY_CHECK_RECENT_LIMIT: usize = 5;

/// 单次糖果检测的结果
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CandyCheckRecord {
    pub status: CandyCheckStatus,
    pub checked_at: DateTime<Utc>,
}

/// 糖果检测的全局设置
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CandyCheckSettings {
    pub model: String,
    pub reasoning_effort: String,
    pub interval_minutes: u32,
    pub request_timeout_seconds: u32,
    pub default_enabled: bool,
    pub pause_on_wrong_answer: bool,
    pub wrong_answer_threshold: u32,
    pub wrong_answer_retry_seconds: u32,
    pub pause_on_request_error: bool,
    pub request_error_threshold: u32,
    pub request_error_retry_seconds: u32,
    pub resume_on_pass: bool,
    pub stop_on_unauthorized: bool,
    pub pause_on_consecutive_429: bool,
    pub pause_on_rate_limit: bool,
    pub rate_limit_cooldown_minutes: u32,
    pub max_concurrency: u32,
}

impl Default for CandyCheckSettings {
    fn default() -> Self {
        Self {
            model: "gpt-6.1-sol".to_owned(),
            reasoning_effort: "medium".to_owned(),
            interval_minutes: 5,
            request_timeout_seconds: 60,
            default_enabled: true,
            pause_on_wrong_answer: true,
            wrong_answer_threshold: 2,
            wrong_answer_retry_seconds: 60,
            pause_on_request_error: true,
            request_error_threshold: 1,
            request_error_retry_seconds: 5,
            resume_on_pass: true,
            stop_on_unauthorized: true,
            pause_on_consecutive_429: false,
            pause_on_rate_limit: false,
            rate_limit_cooldown_minutes: 10,
            max_concurrency: 2,
        }
    }
}

impl CandyCheckSettings {
    /// 校验设置上限与取值；返回首个不合法字段名
    pub fn validate(&self) -> Result<(), &'static str> {
        if self.model.trim().is_empty()
            || self.model.len() > 128
            || self.model.chars().any(char::is_control)
        {
            return Err("model");
        }
        if !matches!(
            self.reasoning_effort.as_str(),
            "minimal" | "low" | "medium" | "high"
        ) {
            return Err("reasoningEffort");
        }
        if !(1..=1080).contains(&self.interval_minutes) {
            return Err("intervalMinutes");
        }
        if !(5..=600).contains(&self.request_timeout_seconds) {
            return Err("requestTimeoutSeconds");
        }
        if !(1..=10).contains(&self.wrong_answer_threshold) {
            return Err("wrongAnswerThreshold");
        }
        if self.wrong_answer_retry_seconds > 3600 {
            return Err("wrongAnswerRetrySeconds");
        }
        if !(1..=10).contains(&self.request_error_threshold) {
            return Err("requestErrorThreshold");
        }
        if self.request_error_retry_seconds > 3600 {
            return Err("requestErrorRetrySeconds");
        }
        if !(1..=1440).contains(&self.rate_limit_cooldown_minutes) {
            return Err("rateLimitCooldownMinutes");
        }
        if !(1..=8).contains(&self.max_concurrency) {
            return Err("maxConcurrency");
        }
        Ok(())
    }
}

/// 回答包含期望数字即通过
#[must_use]
pub fn candy_answer_passes(answer: &str) -> bool {
    answer.contains(CANDY_CHECK_EXPECTED_ANSWER)
}

/// 保留回答预览，按字符截断
#[must_use]
pub fn candy_answer_preview(answer: &str) -> String {
    answer
        .chars()
        .take(CANDY_CHECK_ANSWER_PREVIEW_LIMIT)
        .collect()
}

/// 逐账号糖果检测的状态
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CandyCheckStatus {
    Idle,
    Passed,
    Failed,
    Error,
    Unauthorized,
    RateLimited,
}

impl CandyCheckStatus {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Idle => "idle",
            Self::Passed => "passed",
            Self::Failed => "failed",
            Self::Error => "error",
            Self::Unauthorized => "unauthorized",
            Self::RateLimited => "rate_limited",
        }
    }

    #[must_use]
    pub fn from_db(value: &str) -> Option<Self> {
        match value {
            "idle" => Some(Self::Idle),
            "passed" => Some(Self::Passed),
            "failed" => Some(Self::Failed),
            "error" => Some(Self::Error),
            "unauthorized" => Some(Self::Unauthorized),
            "rate_limited" => Some(Self::RateLimited),
            _ => None,
        }
    }
}

/// 单个账号的糖果检测状态
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CandyCheckState {
    pub account_id: String,
    pub enabled: bool,
    pub status: CandyCheckStatus,
    pub stop_reason: Option<String>,
    pub last_checked_at: Option<DateTime<Utc>>,
    pub last_passed_at: Option<DateTime<Utc>>,
    pub consecutive_wrong_answers: u32,
    pub consecutive_request_errors: u32,
    pub consecutive_401: u32,
    pub consecutive_429: u32,
    pub last_error: Option<String>,
    pub last_answer: Option<String>,
    pub recent_results: Vec<CandyCheckRecord>,
    pub paused_scheduling: bool,
    pub next_check_at: Option<DateTime<Utc>>,
    pub updated_at: DateTime<Utc>,
}

impl CandyCheckState {
    /// 新建账号状态时采用当前默认开关
    #[must_use]
    pub fn new(account_id: impl Into<String>, enabled: bool, now: DateTime<Utc>) -> Self {
        Self {
            account_id: account_id.into(),
            enabled,
            status: CandyCheckStatus::Idle,
            stop_reason: None,
            last_checked_at: None,
            last_passed_at: None,
            consecutive_wrong_answers: 0,
            consecutive_request_errors: 0,
            consecutive_401: 0,
            consecutive_429: 0,
            last_error: None,
            last_answer: None,
            recent_results: Vec::new(),
            paused_scheduling: false,
            next_check_at: None,
            updated_at: now,
        }
    }

    /// 追加一次结果并只保留最近的上限
    pub fn record_result(&mut self, status: CandyCheckStatus, checked_at: DateTime<Utc>) {
        self.recent_results
            .push(CandyCheckRecord { status, checked_at });
        let excess = self
            .recent_results
            .len()
            .saturating_sub(CANDY_CHECK_RECENT_LIMIT);
        if excess > 0 {
            self.recent_results.drain(..excess);
        }
    }
}

/// 检测范围内账号的只读事实
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CandyCheckAccount {
    pub account_id: String,
    pub provider_kind: ProviderKind,
    pub authentication_kind: String,
    pub credential_revision: Revision,
    pub enabled: bool,
}

/// 一次手动检测的账号结果
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CandyCheckOutcome {
    pub account_id: String,
    pub state: CandyCheckState,
    pub passed: bool,
}
