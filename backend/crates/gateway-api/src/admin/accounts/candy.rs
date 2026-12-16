//! 管理端账号糖果检测的 HTTP 路由与响应投影

use axum::{
    Router,
    extract::State,
    http::StatusCode,
    response::IntoResponse,
    routing::{get, post},
};
use gateway_admin::model::candy_check::{CandyCheckSettings, CandyCheckState};
use gateway_core::account::ProviderAccountId;
use serde::{Deserialize, Serialize};

use crate::SessionState;

use super::*;

pub fn router<S>() -> Router<S>
where
    S: SessionState + Clone + Send + Sync + 'static,
{
    Router::new()
        .route(
            "/api/admin/accounts/candy-check/settings",
            get(get_candy_check_settings::<S>).post(update_candy_check_settings::<S>),
        )
        .route(
            "/api/admin/accounts/candy-check/states",
            get(get_candy_check_states::<S>),
        )
        .route(
            "/api/admin/accounts/candy-check/enable",
            post(set_candy_check_enabled::<S>),
        )
        .route(
            "/api/admin/accounts/candy-check/run",
            post(run_candy_check::<S>),
        )
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct CandyCheckSettingsData {
    settings: CandyCheckSettings,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct CandyCheckStateView {
    account_id: String,
    enabled: bool,
    status: &'static str,
    stop_reason: Option<String>,
    last_checked_at: Option<String>,
    last_checked_at_display: Option<String>,
    last_passed_at: Option<String>,
    last_passed_at_display: Option<String>,
    consecutive_wrong_answers: u32,
    consecutive_request_errors: u32,
    consecutive_401: u32,
    consecutive_429: u32,
    last_error: Option<String>,
    last_answer: Option<String>,
    recent_results: Vec<CandyCheckRecordView>,
    paused_scheduling: bool,
    next_check_at: Option<String>,
    next_check_at_display: Option<String>,
    updated_at: String,
    updated_at_display: String,
}

impl CandyCheckStateView {
    fn from_state(state: CandyCheckState, time: crate::time::TimePresenter) -> Self {
        let CandyCheckState {
            account_id,
            enabled,
            status,
            stop_reason,
            last_checked_at,
            last_passed_at,
            consecutive_wrong_answers,
            consecutive_request_errors,
            consecutive_401,
            consecutive_429,
            last_error,
            last_answer,
            recent_results,
            paused_scheduling,
            next_check_at,
            updated_at,
        } = state;
        Self {
            account_id,
            enabled,
            status: status.as_str(),
            stop_reason,
            last_checked_at: last_checked_at.as_ref().map(|value| time.rfc3339(value)),
            last_checked_at_display: last_checked_at.as_ref().map(|value| time.datetime(value)),
            last_passed_at: last_passed_at.as_ref().map(|value| time.rfc3339(value)),
            last_passed_at_display: last_passed_at.as_ref().map(|value| time.datetime(value)),
            consecutive_wrong_answers,
            consecutive_request_errors,
            consecutive_401,
            consecutive_429,
            last_error,
            last_answer,
            recent_results: recent_results
                .into_iter()
                .map(|record| CandyCheckRecordView {
                    status: record.status.as_str(),
                    checked_at: time.rfc3339(&record.checked_at),
                    checked_at_display: time.datetime(&record.checked_at),
                })
                .collect(),
            paused_scheduling,
            next_check_at: next_check_at.as_ref().map(|value| time.rfc3339(value)),
            next_check_at_display: next_check_at.as_ref().map(|value| time.datetime(value)),
            updated_at: time.rfc3339(&updated_at),
            updated_at_display: time.datetime(&updated_at),
        }
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct CandyCheckRecordView {
    status: &'static str,
    checked_at: String,
    checked_at_display: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct CandyCheckStatesData {
    states: Vec<CandyCheckStateView>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct CandyCheckOutcomeView {
    account_id: String,
    passed: bool,
    state: CandyCheckStateView,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct CandyCheckRunData {
    outcomes: Vec<CandyCheckOutcomeView>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct CandyCheckEnableRequest {
    account_ids: Vec<String>,
    enabled: bool,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct CandyCheckRunRequest {
    account_ids: Vec<String>,
}

fn parse_account_ids(ids: Vec<String>) -> Result<Vec<ProviderAccountId>, WireValidationError> {
    ids.into_iter()
        .map(|id| ProviderAccountId::new(id).map_err(|_| WireValidationError::new("accountIds")))
        .collect()
}

async fn get_candy_check_settings<S>(
    _auth: AdminAuth,
    State(state): State<S>,
) -> Result<impl IntoResponse, AdminError>
where
    S: SessionState + Send + Sync,
{
    let settings = state
        .admin_services()
        .candy_check()
        .settings()
        .await
        .map_err(map_service_error)?;
    Ok(AdminResponse::new(
        StatusCode::OK,
        AdminEnvelope::ok(CandyCheckSettingsData { settings }),
    ))
}

async fn update_candy_check_settings<S>(
    auth: AdminAuth,
    State(state): State<S>,
    AdminJson(settings): AdminJson<CandyCheckSettings>,
) -> Result<impl IntoResponse, AdminError>
where
    S: SessionState + Send + Sync,
{
    let settings = state
        .admin_services()
        .candy_check()
        .update_settings(&auth.context().mutation_context(), settings)
        .await
        .map_err(map_service_error)?;
    Ok(AdminResponse::new(
        StatusCode::OK,
        AdminEnvelope::ok(CandyCheckSettingsData { settings }),
    ))
}

async fn get_candy_check_states<S>(
    _auth: AdminAuth,
    State(state): State<S>,
) -> Result<impl IntoResponse, AdminError>
where
    S: SessionState + Send + Sync,
{
    let time = crate::time::TimePresenter::new(state.admin_services().timezone());
    let states = state
        .admin_services()
        .candy_check()
        .states()
        .await
        .map_err(map_service_error)?;
    let data = CandyCheckStatesData {
        states: states
            .into_iter()
            .map(|state| CandyCheckStateView::from_state(state, time))
            .collect(),
    };
    Ok(AdminResponse::new(StatusCode::OK, AdminEnvelope::ok(data)))
}

async fn set_candy_check_enabled<S>(
    auth: AdminAuth,
    State(state): State<S>,
    AdminJson(request): AdminJson<CandyCheckEnableRequest>,
) -> Result<impl IntoResponse, AdminError>
where
    S: SessionState + Send + Sync,
{
    let time = crate::time::TimePresenter::new(state.admin_services().timezone());
    let account_ids = parse_account_ids(request.account_ids).map_err(map_wire_error)?;
    let states = state
        .admin_services()
        .candy_check()
        .set_enabled(
            &auth.context().mutation_context(),
            account_ids,
            request.enabled,
        )
        .await
        .map_err(map_service_error)?;
    let data = CandyCheckStatesData {
        states: states
            .into_iter()
            .map(|state| CandyCheckStateView::from_state(state, time))
            .collect(),
    };
    Ok(AdminResponse::new(StatusCode::OK, AdminEnvelope::ok(data)))
}

async fn run_candy_check<S>(
    auth: AdminAuth,
    State(state): State<S>,
    AdminJson(request): AdminJson<CandyCheckRunRequest>,
) -> Result<impl IntoResponse, AdminError>
where
    S: SessionState + Send + Sync,
{
    let time = crate::time::TimePresenter::new(state.admin_services().timezone());
    let account_ids = parse_account_ids(request.account_ids).map_err(map_wire_error)?;
    let outcomes = state
        .admin_services()
        .candy_check()
        .run_now(&auth.context().mutation_context(), account_ids)
        .await
        .map_err(map_service_error)?;
    let data = CandyCheckRunData {
        outcomes: outcomes
            .into_iter()
            .map(|outcome| CandyCheckOutcomeView {
                account_id: outcome.account_id,
                passed: outcome.passed,
                state: CandyCheckStateView::from_state(outcome.state, time),
            })
            .collect(),
    };
    Ok(AdminResponse::new(StatusCode::OK, AdminEnvelope::ok(data)))
}
