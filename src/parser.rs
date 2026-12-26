use crate::envelope::{Address, RoutingEnvelope};
use crate::message::I2IMessage;
use crate::payload::{Payload, PayloadType};

#[derive(Debug, thiserror::Error)]
pub enum ParseError {
    #[error("missing protocol header: expected I2I/1.0")]
    MissingHeader,
    #[error("missing From header")]
    MissingFrom,
    #[error("missing To header")]
    MissingTo,
    #[error("missing Message-Id header")]
    MissingMessageId,
    #[error("missing Payload-Type header")]
    MissingPayloadType,
    #[error("header line without a colon: {0}")]
    InvalidHeader(String),
    #[error("repeated header: {0}")]
    DuplicateHeader(String),
    #[error("invalid address: {0}")]
    InvalidAddress(String),
    #[error("invalid payload type: {0}")]
    InvalidPayloadType(String),
}

/// Undo the `%XX` forms written by `to_text`; any other `%` is kept.
fn unescape(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    let mut rest = value;
    while let Some(i) = rest.find('%') {
        out.push_str(&rest[..i]);
        let c = match rest.get(i + 1..i + 3) {
            Some("25") => Some('%'),
            Some("0D") => Some('\r'),
            Some("0A") => Some('\n'),
            Some("20") => Some(' '),
            Some("09") => Some('\t'),
            _ => None,
        };
        out.push(c.unwrap_or('%'));
        rest = &rest[i + if c.is_some() { 3 } else { 1 }..];
    }
    out.push_str(rest);
    out
}

/// Split off the first line, without its `\n` or `\r\n`.
fn line(text: &str) -> (&str, &str) {
    let (line, rest) = text.split_once('\n').unwrap_or((text, ""));
    (line.strip_suffix('\r').unwrap_or(line), rest)
}

fn set<T>(slot: &mut Option<T>, value: T, key: &str) -> Result<(), ParseError> {
    match slot.replace(value) {
        None => Ok(()),
        Some(_) => Err(ParseError::DuplicateHeader(key.to_string())),
    }
}

fn address(value: &str) -> Result<Address, ParseError> {
    unescape(value)
        .parse()
        .map_err(|_| ParseError::InvalidAddress(value.to_string()))
}

/// Parse a text-format I2I message.
///
/// Everything after the first blank line is the body, byte for byte. Unknown
/// `Key: value` headers are ignored; repeated known headers are an error.
pub fn parse_message(text: &str) -> Result<I2IMessage, ParseError> {
    let (header, mut rest) = line(text.trim_start());
    if header.trim() != "I2I/1.0" {
        return Err(ParseError::MissingHeader);
    }

    let mut from: Option<Address> = None;
    let mut to: Option<Address> = None;
    let mut reply_to: Option<Address> = None;
    let mut message_id: Option<String> = None;
    let mut payload_type: Option<PayloadType> = None;

    // Header fields until the blank line
    while !rest.is_empty() {
        let (text, after) = line(rest);
        rest = after;
        if text.trim().is_empty() {
            break;
        }
        let (key, value) = text
            .split_once(':')
            .ok_or_else(|| ParseError::InvalidHeader(text.to_string()))?;
        let key = key.trim();
        let value = value.trim_matches([' ', '\t']);
        match key {
            "From" => set(&mut from, address(value)?, key)?,
            "To" => set(&mut to, address(value)?, key)?,
            "Reply-To" => set(&mut reply_to, address(value)?, key)?,
            "Message-Id" if !value.is_empty() => set(&mut message_id, unescape(value), key)?,
            "Payload-Type" => {
                let kind = value
                    .parse()
                    .map_err(|_| ParseError::InvalidPayloadType(value.to_string()))?;
                set(&mut payload_type, kind, key)?
            }
            _ => {} // ignore unknown headers
        }
    }

    let from = from.ok_or(ParseError::MissingFrom)?;
    let to = to.ok_or(ParseError::MissingTo)?;
    let message_id = message_id.ok_or(ParseError::MissingMessageId)?;
    let payload_type = payload_type.ok_or(ParseError::MissingPayloadType)?;

    let envelope = RoutingEnvelope {
        from,
        to,
        reply_to,
        message_id,
    };
    let payload = Payload::new(payload_type, rest);

    Ok(I2IMessage::new(envelope, payload))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::envelope::RoutingMode;

    #[test]
    fn parse_minimal_message() {
        let text = "I2I/1.0\r\nFrom: agent:a\r\nTo: agent:b\r\nMessage-Id: m1\r\nPayload-Type: PING\r\n\r\n";
        let msg = parse_message(text).unwrap();
        assert_eq!(msg.envelope.from, Address::Agent("a".into()));
        assert_eq!(msg.envelope.to, Address::Agent("b".into()));
        assert_eq!(msg.payload.payload_type, PayloadType::Ping);
        assert_eq!(msg.envelope.message_id, "m1");
    }

    #[test]
    fn parse_with_reply_to() {
        let text = "I2I/1.0\r\nFrom: agent:a\r\nTo: group:g\r\nReply-To: agent:c\r\nMessage-Id: m2\r\nPayload-Type: SPEECH_ACT\r\n\r\nINFORM|hello";
        let msg = parse_message(text).unwrap();
        assert_eq!(msg.envelope.reply_to, Some(Address::Agent("c".into())));
        assert_eq!(msg.payload.body, "INFORM|hello");
        assert_eq!(msg.envelope.routing_mode(), RoutingMode::Multicast);
    }

    #[test]
    fn parse_broadcast() {
        let text =
            "I2I/1.0\r\nFrom: agent:x\r\nTo: all\r\nMessage-Id: m3\r\nPayload-Type: PONG\r\n\r\n";
        let msg = parse_message(text).unwrap();
        assert_eq!(msg.envelope.to, Address::All);
        assert_eq!(msg.envelope.routing_mode(), RoutingMode::Broadcast);
    }

    #[test]
    fn parse_missing_header() {
        let text = "NOT-I2I\r\nFrom: agent:a\r\nTo: agent:b\r\nMessage-Id: m\r\nPayload-Type: PING\r\n\r\n";
        assert!(parse_message(text).is_err());
    }

    #[test]
    fn parse_missing_from() {
        let text = "I2I/1.0\r\nTo: agent:b\r\nMessage-Id: m\r\nPayload-Type: PING\r\n\r\n";
        assert!(matches!(parse_message(text), Err(ParseError::MissingFrom)));
    }

    #[test]
    fn parse_missing_to() {
        let text = "I2I/1.0\r\nFrom: agent:a\r\nMessage-Id: m\r\nPayload-Type: PING\r\n\r\n";
        assert!(matches!(parse_message(text), Err(ParseError::MissingTo)));
    }

    #[test]
    fn parse_invalid_payload_type() {
        let text = "I2I/1.0\r\nFrom: agent:a\r\nTo: agent:b\r\nMessage-Id: m\r\nPayload-Type: BOGUS\r\n\r\n";
        assert!(matches!(
            parse_message(text),
            Err(ParseError::InvalidPayloadType(_))
        ));
    }
}
