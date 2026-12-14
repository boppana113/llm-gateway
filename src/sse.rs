use serde::Deserialize;
use std::fmt;

#[derive(Debug, Deserialize)]
pub struct Usage {
    pub input_tokens: Option<u32>,
    pub output_tokens: u32,
}

#[derive(Debug, PartialEq, Default)]
pub struct Totals {
    pub input_tokens: u32,
    pub output_tokens: u32,
}

impl fmt::Display for Totals {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "in={} out={}", self.input_tokens, self.output_tokens)
    }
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
    MessageStart {
        message: Message,
    },
    ContentBlockDelta {
        delta: TextDelta,
    },
    MessageDelta {
        usage: Usage,
    },
    MessageStop,
    Ping,
    #[serde(other)]
    Other,
}

pub fn parse_line(line: &str) -> Result<Option<Event>, serde_json::Error> {
    let Some(json) = line.strip_prefix("data: ") else {
        return Ok(None);
    };

    let event: Event = serde_json::from_str(json)?;

    Ok(Some(event))
}

pub fn events(stream: &str) -> impl Iterator<Item = Result<Event, serde_json::Error>> + '_ {
    stream.lines().filter_map(|s| parse_line(s).transpose())
}

pub fn usage(stream: &str) -> Result<Totals, serde_json::Error> {
    let mut total = Totals::default();
    for e in events(stream) {
        let e = e?;
        match e {
            Event::MessageStart { message } => {
                total.input_tokens = message.usage.input_tokens.unwrap_or(0);
            }
            Event::MessageDelta { usage } => {
                if let Some(n) = usage.input_tokens {
                    total.input_tokens = n;
                }
                total.output_tokens = usage.output_tokens;
            }
            _ => {}
        }
    }
    Ok(total)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn message_stop_parses() {
        let e: Event = serde_json::from_str(r#"{"type":"message_stop"}"#).unwrap();
        assert!(matches!(e, Event::MessageStop));
    }

    #[test]
    fn event_content_block_delta_deserialize() {
        let e = serde_json::from_str(r#"{"type":"content_block_delta","delta":{"text":"Hi"}}"#)
            .unwrap();

        let Event::ContentBlockDelta { delta } = e else {
            panic!("wrong variant: {e:?}")
        };
        assert_eq!(delta.text, "Hi");
    }

    #[test]
    fn message_start_deserialize() {
        let e =
            serde_json::from_str(r#"{"type":"message_start","message":{"usage":{"input_tokens":10, "output_tokens":10}}}"#).unwrap();

        let Event::MessageStart { message } = e else {
            panic!("wrong variant: {e:?}")
        };
        assert_eq!(message.usage.input_tokens, Some(10));
        assert_eq!(message.usage.output_tokens, 10);
    }

    #[test]
    fn event_line_is_none() {
        assert!(matches!(parse_line("event: ping"), Ok(None)));
    }
    #[test]
    fn blank_line_is_none() {
        assert!(matches!(parse_line(""), Ok(None)));
    }
    #[test]
    fn data_line_parses_event() {
        assert!(matches!(
            parse_line(r#"data: {"type":"ping"}"#),
            Ok(Some(Event::Ping))
        ));
    }

    #[test]
    fn unknown_type_is_other() {
        assert!(matches!(
            parse_line(r#"data: {"type":"content_block_stop"}"#),
            Ok(Some(Event::Other))
        ));
    }

    #[test]
    fn bad_json_is_err() {
        assert!(parse_line(r#"data: garbage"#).is_err());
    }

    #[test]
    fn fixture_stream_total() {
        let stream = include_str!("../tests/fixtures/anthropic_stream.txt");
        assert_eq!(
            usage(stream).unwrap(),
            Totals {
                input_tokens: 25,
                output_tokens: 12
            }
        );
    }

    #[test]
    fn stream_events() {
        let stream = include_str!("../tests/fixtures/anthropic_stream.txt");
        assert_eq!(events(stream).count(), 4)
    }

    #[test]
    fn totals_display() {
        let t = Totals {
            input_tokens: 25,
            output_tokens: 12,
        };
        assert_eq!(t.to_string(), "in=25 out=12");
    }
}
