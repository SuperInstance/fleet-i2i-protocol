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
    #[error("invalid address: {0}")]
    InvalidAddress(String),
    #[error("invalid payload type: {0}")]
    InvalidPayloadType(String),
}

/// Parse a text-format I2I message.
pub fn parse_message(text: &str) -> Result<I2IMessage, ParseError> {
    let text = text.trim_start();
    let mut lines = text.lines();

    // Header line
    let header = lines.next().ok_or(ParseError::MissingHeader)?;
    if header.trim() != "I2I/1.0" {
        return Err(ParseError::MissingHeader);
    }

    let mut from: Option<Address> = None;
    let mut to: Option<Address> = None;
    let mut reply_to: Option<Address> = None;
    let mut message_id: Option<String> = None;
    let mut payload_type: Option<PayloadType> = None;

    // Parse header fields until blank line
    for line in &mut lines {
        let line = line.trim();
        if line.is_empty() {
            break;
        }
        if let Some((key, value)) = line.split_once(':') {
            let key = key.trim();
            let value = value.trim();
            match key {
                "From" => {
                    from = Some(
                        value
                            .parse()
                            .map_err(|_| ParseError::InvalidAddress(value.to_string()))?,
                    );
                }
                "To" => {
                    to = Some(
                        value
                            .parse()
                            .map_err(|_| ParseError::InvalidAddress(value.to_string()))?,
                    );
                }
                "Reply-To" => {
                    reply_to = Some(
                        value
                            .parse()
                            .map_err(|_| ParseError::InvalidAddress(value.to_string()))?,
                    );
                }
                "Message-Id" => {
                    message_id = Some(value.to_string());
                }
                "Payload-Type" => {
                    payload_type = Some(
                        value
                            .parse()
                            .map_err(|_| ParseError::InvalidPayloadType(value.to_string()))?,
                    );
                }
                _ => {} // ignore unknown headers
            }
        }
    }

    let from = from.ok_or(ParseError::MissingFrom)?;
    let to = to.ok_or(ParseError::MissingTo)?;
    let message_id = message_id.ok_or(ParseError::MissingMessageId)?;
    let payload_type = payload_type.ok_or(ParseError::MissingPayloadType)?;

    // Remainder is body
    let body: String = lines.collect::<Vec<_>>().join("\n");

    let envelope = RoutingEnvelope {
        from,
        to,
        reply_to,
        message_id,
    };
    let payload = Payload::new(payload_type, body);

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
        let text = "I2I/1.0\r\nFrom: agent:x\r\nTo: all\r\nMessage-Id: m3\r\nPayload-Type: PONG\r\n\r\n";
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
        assert!(matches!(parse_message(text), Err(ParseError::InvalidPayloadType(_))));
    }
}
