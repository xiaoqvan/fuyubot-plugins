use super::*;

#[test]
fn parses_fxtwitter_grok_translation() {
    let value = serde_json::json!({
        "code": 200,
        "tweet": {
            "translation": {
                "text": "阿丽娜·克洛弗 / Alina Clover",
                "source_lang": "ja",
                "target_lang": "zh-cn",
                "provider": "grok"
            }
        }
    });
    assert_eq!(parse(&value).unwrap(), "阿丽娜·克洛弗 / Alina Clover");
}

#[test]
fn rejects_missing_or_failed_translation() {
    assert!(parse(&serde_json::json!({})).is_err());
    assert!(
        parse(&serde_json::json!({ "code": 200, "tweet": { "translation": { "text": " " } } }))
            .is_err()
    );
    let error = parse(&serde_json::json!({ "code": 404, "message": "NOT_FOUND" })).unwrap_err();
    assert!(error.contains("NOT_FOUND"), "{error}");
}

#[test]
fn translation_url_uses_configured_instance_and_zh_suffix() {
    let post = crate::model::from_tweet(&serde_json::json!({
        "id": "2126840296675885102",
        "author": { "screen_name": "jack" }
    }))
    .unwrap();
    let config = Config {
        api_base: "https://api.fxtwitter.com/".to_owned(),
        ..Config::default()
    };
    assert_eq!(
        translation_url(&config, &post),
        "https://api.fxtwitter.com/jack/status/2126840296675885102/zh"
    );
}
