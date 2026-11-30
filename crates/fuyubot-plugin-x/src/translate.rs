//! FxTwitter / Grok 翻译：非中文帖子的卡片默认请求中文译文。
//!
//! 使用配置的 FxTwitter 实例 /status/{id}/zh，不需要额外 key；
//! 网络不通或接口没有返回译文时保留原文，不阻塞发送。

use serde_json::Value;

use crate::config::Config;
use crate::http::Agent;
use crate::model::Post;

/// 这条帖子要不要翻译：中文不翻，只有链接的帖子也不翻。
pub fn needs(post: &Post) -> bool {
    let lang = post.lang.to_ascii_lowercase();
    if lang.starts_with("zh") || post.article.is_some() {
        return false;
    }
    let text = post.translation_text().trim();
    if text.is_empty() {
        return false;
    }
    if text.starts_with("http") && !text.contains(' ') {
        return false;
    }
    if lang.is_empty() {
        return text.chars().any(|ch| ch.is_ascii_alphabetic());
    }
    true
}

/// 调 FxTwitter 的 /zh 接口，返回 Grok 中文译文。
pub async fn to_chinese(agent: &Agent, config: &Config, post: &Post) -> Result<String, String> {
    if post.translation_text().trim().is_empty() {
        return Err("没有可翻译的正文".to_owned());
    }
    let value = agent
        .get_json(&translation_url(config, post))
        .await
        .map_err(|error| error.0)?;
    parse(&value)
}

fn translation_url(config: &Config, post: &Post) -> String {
    let base = config.api_base.trim_end_matches('/');
    let screen_name = if post.author.screen_name.is_empty() {
        "i"
    } else {
        post.author.screen_name.as_str()
    };
    format!("{base}/{screen_name}/status/{}/zh", post.id)
}

/// /zh 的译文在 tweet.translation.text。
fn parse(value: &Value) -> Result<String, String> {
    let code = value.get("code").and_then(Value::as_i64).unwrap_or(200);
    if code != 200 {
        let message = value
            .get("message")
            .and_then(Value::as_str)
            .unwrap_or("FxTwitter 翻译返回错误");
        return Err(format!("{message}（{code}）"));
    }
    value
        .get("tweet")
        .and_then(|tweet| tweet.get("translation"))
        .and_then(|translation| translation.get("text"))
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .map(str::to_owned)
        .ok_or_else(|| "FxTwitter 没有返回中文译文".to_owned())
}

#[cfg(test)]
#[path = "../tests/unit/translate.rs"]
mod tests;
