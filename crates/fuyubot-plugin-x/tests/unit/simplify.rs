use super::*;
use serde_json::json;

#[test]
fn html_text_json_carries_the_parse_mode() {
    let value = text_json(&Text::html("<b>hi</b>"));
    assert_eq!(value["parse_mode"], json!("html"));
    assert_eq!(value["text"], json!("<b>hi</b>"));
}

#[test]
fn command_of_parses_name_args_and_addressing() {
    let update = json!({
        "message": {
            "chat_id": 1,
            "id": 2,
            "content": {
                "@type": "messageText",
                "text": { "text": "/X@SomeBot  https://x.com/a/status/9" }
            }
        }
    });
    let command = command_of(&update).expect("应解析出命令");
    assert_eq!(command.name, "x");
    assert_eq!(command.args, "https://x.com/a/status/9");
    assert_eq!(command.addressed_to.as_deref(), Some("SomeBot"));
    assert!(command.is("x"));
}

#[test]
fn addressed_commands_only_answer_our_own_name() {
    let mut command = Command {
        chat_id: 1,
        message_id: 2,
        name: "x".to_owned(),
        args: String::new(),
        addressed_to: Some("OtherBot".to_owned()),
        text: "/x@OtherBot".to_owned(),
        is_channel_post: false,
    };
    assert!(!command.is_for(&["FuyuBot".to_owned()]));
    assert!(command.is_for(&["OtherBot".to_owned()]));

    // 裸命令谁都可以响应。
    command.addressed_to = None;
    assert!(command.is_for(&["FuyuBot".to_owned()]));
}

#[test]
fn album_params_carry_every_item_and_one_caption() {
    let params = SendAlbumParams {
        medias: vec![
            Media::photo(InputFile::remote("https://example.test/1.jpg")).size(100, 100),
            Media::photo(InputFile::remote("https://example.test/2.jpg")).size(100, 100),
        ],
        caption: Some(Text::html("<b>标题</b>")),
        timeout_ms: 1000,
        reply_to_message_id: Some(77),
    };
    let render = |text: &Text| text_json(text);
    let args = album_params(-100, &params, &render);
    assert_eq!(args["chat_id"], json!(-100));
    assert_eq!(
        args["reply_to"]["@type"],
        json!("inputMessageReplyToMessage")
    );
    assert_eq!(args["reply_to"]["message_id"], json!(77));
    let contents = args["input_message_contents"].as_array().expect("应是数组");
    assert_eq!(contents.len(), 2);
    for content in contents {
        assert_eq!(content["caption"]["parse_mode"], json!("html"));
    }
}

#[test]
fn send_params_carry_reply_and_inline_keyboard() {
    let params = SendMessageParams {
        text: Some(Text::plain("正文")),
        reply_to_message_id: Some(77),
        reply_markup: Some(json!({
            "@type": "replyMarkupInlineKeyboard",
            "rows": [[{
                "@type": "inlineKeyboardButton",
                "text": "即时预览",
                "url": "https://i.fxtwitter.com/a/status/1"
            }]]
        })),
        ..Default::default()
    };
    let render = |text: &Text| text_json(text);
    let args = send_params(42, &params, &render);
    assert_eq!(args["reply_to"]["message_id"], json!(77));
    assert_eq!(
        args["reply_markup"]["rows"][0][0]["url"],
        json!("https://i.fxtwitter.com/a/status/1")
    );
}

#[test]
fn default_send_params_omit_reply_and_markup() {
    let params = SendMessageParams::text("正文");
    let render = |text: &Text| text_json(text);
    let args = send_params(42, &params, &render);
    assert!(args.get("reply_to").is_none());
    assert!(args.get("reply_markup").is_none());
}
