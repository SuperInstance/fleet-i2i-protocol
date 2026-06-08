use serde::{Deserialize, Serialize};

/// The type of payload carried by an I2I message.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PayloadType {
    /// A speech act (inform, request, promise, etc.).
    SpeechAct,
    /// A commitment-condition update.
    CCUpdate,
    /// A role change notification.
    RoleChange,
    /// Connectivity check.
    Ping,
    /// Connectivity response.
    Pong,
}

impl std::fmt::Display for PayloadType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PayloadType::SpeechAct => write!(f, "SPEECH_ACT"),
            PayloadType::CCUpdate => write!(f, "CC_UPDATE"),
            PayloadType::RoleChange => write!(f, "ROLE_CHANGE"),
            PayloadType::Ping => write!(f, "PING"),
            PayloadType::Pong => write!(f, "PONG"),
        }
    }
}

impl std::str::FromStr for PayloadType {
    type Err = PayloadError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "SPEECH_ACT" => Ok(PayloadType::SpeechAct),
            "CC_UPDATE" => Ok(PayloadType::CCUpdate),
            "ROLE_CHANGE" => Ok(PayloadType::RoleChange),
            "PING" => Ok(PayloadType::Ping),
            "PONG" => Ok(PayloadType::Pong),
            _ => Err(PayloadError::UnknownPayloadType(s.to_string())),
        }
    }
}

/// A speech act variant.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SpeechActKind {
    Inform,
    Request,
    Promise,
    Declare,
    Prohibit,
    Permit,
}

impl std::fmt::Display for SpeechActKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SpeechActKind::Inform => write!(f, "INFORM"),
            SpeechActKind::Request => write!(f, "REQUEST"),
            SpeechActKind::Promise => write!(f, "PROMISE"),
            SpeechActKind::Declare => write!(f, "DECLARE"),
            SpeechActKind::Prohibit => write!(f, "PROHIBIT"),
            SpeechActKind::Permit => write!(f, "PERMIT"),
        }
    }
}

/// The payload body of an I2I message.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Payload {
    pub payload_type: PayloadType,
    pub body: String,
}

impl Payload {
    pub fn new(pt: PayloadType, body: impl Into<String>) -> Self {
        Self {
            payload_type: pt,
            body: body.into(),
        }
    }

    pub fn speech_act(kind: SpeechActKind, content: impl std::fmt::Display) -> Self {
        Self::new(PayloadType::SpeechAct, format!("{kind}|{content}"))
    }

    pub fn ping() -> Self {
        Self::new(PayloadType::Ping, "")
    }

    pub fn pong() -> Self {
        Self::new(PayloadType::Pong, "")
    }

    pub fn cc_update(content: impl Into<String>) -> Self {
        Self::new(PayloadType::CCUpdate, content.into())
    }

    pub fn role_change(content: impl Into<String>) -> Self {
        Self::new(PayloadType::RoleChange, content.into())
    }
}

#[derive(Debug, thiserror::Error)]
pub enum PayloadError {
    #[error("unknown payload type: {0}")]
    UnknownPayloadType(String),
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::str::FromStr;

    #[test]
    fn payload_type_roundtrip() {
        for pt in [
            PayloadType::SpeechAct,
            PayloadType::CCUpdate,
            PayloadType::RoleChange,
            PayloadType::Ping,
            PayloadType::Pong,
        ] {
            assert_eq!(PayloadType::from_str(&pt.to_string()).unwrap(), pt);
        }
    }

    #[test]
    fn payload_type_invalid() {
        assert!(PayloadType::from_str("NOPE").is_err());
    }

    #[test]
    fn speech_act_payload() {
        let p = Payload::speech_act(SpeechActKind::Inform, "sky is blue");
        assert_eq!(p.payload_type, PayloadType::SpeechAct);
        assert_eq!(p.body, "INFORM|sky is blue");
    }

    #[test]
    fn ping_pong() {
        assert_eq!(Payload::ping().payload_type, PayloadType::Ping);
        assert_eq!(Payload::pong().payload_type, PayloadType::Pong);
    }
}
