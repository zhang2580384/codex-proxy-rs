//! 糖果检测设置校验与回答判定

use gateway_admin::model::candy_check::{
    CANDY_CHECK_ANSWER_PREVIEW_LIMIT, CandyCheckSettings, candy_answer_passes, candy_answer_preview,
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
