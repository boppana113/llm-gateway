use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct Usage {
    input_tokens: Option<u32>,
    output_tokens: u32,
}

#[derive(Debug, Deserialize)]
pub struct Message {
    usage: Usage,
}

#[derive(Debug, Deserialize)]
pub struct TextDelta {
    text: String,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Event {
    MessageStart { message: Message },
    ContentBlockDelta { delta: TextDelta },
    MessageDelta { usage: Usage },
    MessageStop,
    Ping,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_serde_json() {
        let e: Event = serde_json::from_str(r#"{"type":"message_stop"}"#).unwrap();
        assert!(matches!(e, Event::MessageStop));
    }

    #[test]
    fn test_event_content_block_delta_deserialize() {
        let e = serde_json::from_str(r#"{"type":"content_block_delta","delta":{"text":"Hi"}}"#)
            .unwrap();

        let Event::ContentBlockDelta { delta } = e else {
            panic!("wrong variant: {e:?}")
        };
        assert_eq!(delta.text, "Hi");
    }

    #[test]
    fn test_message_start_deserialize() {
        let e =
            serde_json::from_str(r#"{"type":"message_start","message":{"usage":{"input_tokens":10, "output_tokens":10}}}"#).unwrap();

        let Event::MessageStart { message } = e else {
            panic!("wrong variant: {e:?}")
        };
        assert_eq!(message.usage.input_tokens, Some(10));
        assert_eq!(message.usage.output_tokens, 10);
    }
}
