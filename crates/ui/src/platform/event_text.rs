//! The part of the event stream format this app's own server writes: `data:` lines, comments and
//! blank lines.

const EVENT_END: &[u8] = b"\n\n";
const DATA_FIELD: &str = "data:";

/// Puts messages back together from the pieces a connection delivers.
#[derive(Default)]
pub struct EventText {
    pending: Vec<u8>,
}

impl EventText {
    /// The messages that are complete now.
    pub fn push(&mut self, bytes: &[u8]) -> Vec<String> {
        self.pending.extend_from_slice(bytes);
        let mut messages = Vec::new();
        while let Some(end) = find(&self.pending, EVENT_END) {
            let rest = self.pending.split_off(end + EVENT_END.len());
            let event = std::mem::replace(&mut self.pending, rest);
            messages.extend(data_of(&String::from_utf8_lossy(&event)));
        }
        messages
    }
}

fn find(text: &[u8], pattern: &[u8]) -> Option<usize> {
    text.windows(pattern.len()).position(|part| part == pattern)
}

/// The event's data lines, joined; `None` for a comment.
fn data_of(event: &str) -> Option<String> {
    let lines: Vec<&str> = event
        .lines()
        .filter_map(|line| line.strip_prefix(DATA_FIELD))
        .map(|data| data.strip_prefix(' ').unwrap_or(data))
        .collect();
    (!lines.is_empty()).then(|| lines.join("\n"))
}

#[cfg(test)]
mod tests {
    use super::EventText;

    #[test]
    fn a_message_in_pieces_arrives_once_it_is_whole() {
        let mut text = EventText::default();
        assert!(
            text.push("data: {\"name\":\"caf\u{e9}".as_bytes())
                .is_empty()
        );
        assert!(text.push(b"\"}\n").is_empty());
        assert_eq!(
            text.push(b"\ndata: 2\n\nda"),
            ["{\"name\":\"caf\u{e9}\"}", "2"]
        );
        assert_eq!(text.push(b"ta: 3\n\n"), ["3"]);
    }

    #[test]
    fn keep_alive_comments_are_not_messages() {
        let mut text = EventText::default();
        assert!(text.push(b": keep-alive\n\n").is_empty());
        assert_eq!(text.push(b"data: a\ndata: b\n\n"), ["a\nb"]);
    }
}
