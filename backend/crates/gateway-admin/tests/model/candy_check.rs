//! 糖果检测设置校验与回答判定

use gateway_admin::model::candy_check::{
    CANDY_CHECK_ANSWER_PREVIEW_LIMIT, CANDY_CHECK_RECENT_LIMIT, CandyCheckSettings,
    CandyCheckState, CandyCheckStatus, candy_answer_passes, candy_answer_preview,
};

#[test]
fn default_settings_are_valid() {
    assert!(CandyCheckSettings::default().validate().is_ok());
}

#[test]
fn settings_validation_rejects_out_of_range_values() {
    let invalid_model = CandyCheckSettings {
        model: " ".to_owned(),
        ..CandyCheckSettings::default()
    };
    assert_eq!(invalid_model.validate(), Err("model"));
    let invalid_interval = CandyCheckSettings {
        interval_minutes: 0,
        ..CandyCheckSettings::default()
    };
    assert_eq!(invalid_interval.validate(), Err("intervalMinutes"));
    let invalid_effort = CandyCheckSettings {
        reasoning_effort: "extreme".to_owned(),
        ..CandyCheckSettings::default()
    };
    assert_eq!(invalid_effort.validate(), Err("reasoningEffort"));
    let invalid_concurrency = CandyCheckSettings {
        max_concurrency: 0,
        ..CandyCheckSettings::default()
    };
    assert_eq!(invalid_concurrency.validate(), Err("maxConcurrency"));
    assert!(CandyCheckSettings::default().validate().is_ok());
}

#[test]
fn answer_passes_only_when_it_contains_expected_number() {
    assert!(candy_answer_passes("21"));
    assert!(candy_answer_passes("答案是 21"));
    assert!(!candy_answer_passes("答案是 20"));
    assert!(!candy_answer_passes(""));
}

#[test]
fn answer_preview_is_bounded() {
    let answer = "1".repeat(CANDY_CHECK_ANSWER_PREVIEW_LIMIT + 10);
    assert_eq!(
        candy_answer_preview(&answer).chars().count(),
        CANDY_CHECK_ANSWER_PREVIEW_LIMIT
    );
}

#[test]
fn recent_results_keep_only_the_latest_five() {
    let start: chrono::DateTime<chrono::Utc> = "2026-01-01T00:00:00Z".parse().unwrap();
    let mut state = CandyCheckState::new("account", true, start);
    for index in 0..7 {
        let status = if index % 2 == 0 {
            CandyCheckStatus::Failed
        } else {
            CandyCheckStatus::Error
        };
        state.record_result(status, start + chrono::Duration::seconds(i64::from(index)));
    }
    assert_eq!(state.recent_results.len(), CANDY_CHECK_RECENT_LIMIT);
    assert_eq!(
        state.recent_results[0].checked_at,
        start + chrono::Duration::seconds(2)
    );
    assert_eq!(
        state.recent_results[4].checked_at,
        start + chrono::Duration::seconds(6)
    );
}
