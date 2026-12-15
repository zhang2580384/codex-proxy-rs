//! 糖果检测设置校验与回答判定

use gateway_admin::model::candy_check::{
    CANDY_CHECK_ANSWER_PREVIEW_LIMIT, CandyCheckSettings, candy_answer_passes,
    candy_answer_preview,
};

#[test]
fn default_settings_are_valid() {
    assert!(CandyCheckSettings::default().validate().is_ok());
}

#[test]
fn settings_validation_rejects_out_of_range_values() {
    let mut settings = CandyCheckSettings::default();
    settings.model = " ".to_owned();
    assert_eq!(settings.validate(), Err("model"));
    settings.model = "gpt-6.1-sol".to_owned();
    settings.interval_minutes = 0;
    assert_eq!(settings.validate(), Err("intervalMinutes"));
    settings.interval_minutes = 5;
    settings.reasoning_effort = "extreme".to_owned();
    assert_eq!(settings.validate(), Err("reasoningEffort"));
    settings.reasoning_effort = "medium".to_owned();
    settings.max_concurrency = 0;
    assert_eq!(settings.validate(), Err("maxConcurrency"));
    settings.max_concurrency = 2;
    assert!(settings.validate().is_ok());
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
