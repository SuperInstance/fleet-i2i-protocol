use crate::envelope::{Address, RoutingEnvelope};
use crate::parser::ParseError;
use crate::payload::Payload;

/// Protocol version.
pub const PROTOCOL_HEADER: &str = "I2I/1.0";

/// A complete I2I protocol message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct I2IMessage {
    pub envelope: RoutingEnvelope,
    pub payload: Payload,
}

impl I2IMessage {
    pub fn new(envelope: RoutingEnvelope, payload: Payload) -> Self {
        Self { envelope, payload }
    }

    /// Serialize to the text protocol format. In header values, `%`, line
    /// breaks and edge spaces or tabs are written as `%XX`. An empty address
    /// name or message id gives text that does not parse.
    pub fn to_text(&self) -> String {
        let mut lines = Vec::new();
        lines.push(PROTOCOL_HEADER.to_string());
        lines.push(format!("From: {}", escape(&self.envelope.from.to_string())));
        lines.push(format!("To: {}", escape(&self.envelope.to.to_string())));
        if let Some(ref rt) = self.envelope.reply_to {
            lines.push(format!("Reply-To: {}", escape(&rt.to_string())));
        }
        lines.push(format!("Message-Id: {}", escape(&self.envelope.message_id)));
        lines.push(format!("Payload-Type: {}", self.payload.payload_type));
        lines.push(String::new()); // blank line separator
        lines.push(self.payload.body.clone());
        lines.join("\r\n")
    }

    /// Deserialize from the text protocol format.
    pub fn from_text(text: &str) -> Result<Self, ParseError> {
        crate::parser::parse_message(text)
    }

    /// Convenience: create a simple unicast message.
    pub fn unicast(from: &str, to: &str, payload: Payload) -> Self {
        let env = RoutingEnvelope::new(Address::Agent(from.into()), Address::Agent(to.into()));
        Self::new(env, payload)
    }

    /// Convenience: create a multicast message.
    pub fn multicast(from: &str, group: &str, payload: Payload) -> Self {
        let env = RoutingEnvelope::new(Address::Agent(from.into()), Address::Group(group.into()));
        Self::new(env, payload)
    }

    /// Convenience: create an anycast message.
    pub fn anycast(from: &str, group: &str, payload: Payload) -> Self {
        let env = RoutingEnvelope::new(Address::Agent(from.into()), Address::Any(group.into()));
        Self::new(env, payload)
    }

    /// Convenience: create a broadcast message.
    pub fn broadcast(from: &str, payload: Payload) -> Self {
        let env = RoutingEnvelope::new(Address::Agent(from.into()), Address::All);
        Self::new(env, payload)
    }
}

fn escape(value: &str) -> String {
    let last = value.len().saturating_sub(1);
    let mut out = String::with_capacity(value.len());
    for (i, c) in value.char_indices() {
        match c {
            '%' => out.push_str("%25"),
            '\r' => out.push_str("%0D"),
            '\n' => out.push_str("%0A"),
            ' ' if i == 0 || i == last => out.push_str("%20"),
            '\t' if i == 0 || i == last => out.push_str("%09"),
            c => out.push(c),
        }
    }
    out
}

impl serde::Serialize for I2IMessage {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeStruct;
        let mut st = s.serialize_struct("I2IMessage", 2)?;
        st.serialize_field("envelope", &self.envelope)?;
        st.serialize_field("payload", &self.payload)?;
        st.end()
    }
}

impl<'de> serde::Deserialize<'de> for I2IMessage {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        use serde::Deserialize;
        #[derive(Deserialize)]
        struct Helper {
            envelope: RoutingEnvelope,
            payload: Payload,
        }
        let h = Helper::deserialize(d)?;
        Ok(I2IMessage::new(h.envelope, h.payload))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::payload::PayloadType;

    #[test]
    fn message_text_roundtrip() {
        let env = RoutingEnvelope::new(
            Address::Agent("alice".into()),
            Address::Group("planners".into()),
        )
        .with_message_id("msg-1");
        let payload = Payload::new(PayloadType::Ping, "");
        let msg = I2IMessage::new(env, payload);
        let text = msg.to_text();
        let back = I2IMessage::from_text(&text).unwrap();
        assert_eq!(back.envelope.from, Address::Agent("alice".into()));
        assert_eq!(back.envelope.to, Address::Group("planners".into()));
        assert_eq!(back.payload.payload_type, PayloadType::Ping);
        assert_eq!(back.envelope.message_id, "msg-1");
    }

    #[test]
    fn message_json_roundtrip() {
        let msg = I2IMessage::unicast("a", "b", Payload::ping());
        let json = serde_json::to_string(&msg).unwrap();
        let back: I2IMessage = serde_json::from_str(&json).unwrap();
        assert_eq!(msg, back);
    }

    #[test]
    fn unicast_convenience() {
        let msg = I2IMessage::unicast("a", "b", Payload::ping());
        assert_eq!(
            msg.envelope.routing_mode(),
            crate::envelope::RoutingMode::Unicast
        );
    }

    #[test]
    fn multicast_convenience() {
        let msg = I2IMessage::multicast("a", "grp", Payload::ping());
        assert_eq!(
            msg.envelope.routing_mode(),
            crate::envelope::RoutingMode::Multicast
        );
    }

    #[test]
    fn anycast_convenience() {
        let msg = I2IMessage::anycast("a", "grp", Payload::ping());
        assert_eq!(
            msg.envelope.routing_mode(),
            crate::envelope::RoutingMode::Anycast
        );
    }

    #[test]
    fn broadcast_convenience() {
        let msg = I2IMessage::broadcast("a", Payload::ping());
        assert_eq!(
            msg.envelope.routing_mode(),
            crate::envelope::RoutingMode::Broadcast
        );
    }

    #[test]
    fn message_with_reply_to_roundtrip() {
        let env = RoutingEnvelope::new(Address::Agent("a".into()), Address::Agent("b".into()))
            .with_reply_to(Address::Agent("c".into()))
            .with_message_id("msg-2");
        let msg = I2IMessage::new(
            env,
            Payload::speech_act(crate::payload::SpeechActKind::Request, "do thing"),
        );
        let text = msg.to_text();
        let back = I2IMessage::from_text(&text).unwrap();
        assert_eq!(back.envelope.reply_to, Some(Address::Agent("c".into())));
    }

    #[test]
    fn message_with_body_roundtrip() {
        let env = RoutingEnvelope::new(Address::Agent("x".into()), Address::Agent("y".into()))
            .with_message_id("msg-3");
        let payload = Payload::cc_update("cc:safety=active");
        let msg = I2IMessage::new(env, payload);
        let text = msg.to_text();
        let back = I2IMessage::from_text(&text).unwrap();
        assert_eq!(back.payload.body, "cc:safety=active");
    }
}
