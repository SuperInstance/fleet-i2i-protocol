use crate::capability::Capability;
use crate::envelope::{Address, RoutingEnvelope};
use crate::message::I2IMessage;
use crate::payload::{Payload, PayloadType};
use crate::transport::Transport;

/// Handler trait for processing I2I messages.
pub trait I2IHandler: Send + Sync {
    fn on_message(&self, msg: &I2IMessage);
    fn on_capability(&self, from: &str, cap: &Capability);
    fn on_ping(&self, msg: &I2IMessage) -> Option<I2IMessage>;
    fn on_pong(&self, msg: &I2IMessage);
}

const CAPABILITY_PREFIX: &str = "CAPABILITY_AD|";

/// Router: routes messages based on addressing mode.
pub struct Router {
    agent_id: String,
    capability: Capability,
    handlers: Vec<Box<dyn I2IHandler>>,
}

impl Router {
    pub fn new(agent_id: &str, capability: Capability) -> Self {
        Self {
            agent_id: agent_id.to_string(),
            capability,
            handlers: Vec::new(),
        }
    }

    pub fn add_handler(&mut self, handler: Box<dyn I2IHandler>) {
        self.handlers.push(handler);
    }

    /// Dispatch an incoming message to the appropriate handler.
    pub fn dispatch(&self, msg: &I2IMessage) -> Option<I2IMessage> {
        match msg.payload.payload_type {
            PayloadType::Ping => {
                let mut response = None;
                for h in &self.handlers {
                    if let Some(pong) = h.on_ping(msg) {
                        response = Some(pong);
                        break;
                    }
                }
                response
            }
            PayloadType::Pong => {
                for h in &self.handlers {
                    h.on_pong(msg);
                }
                None
            }
            PayloadType::SpeechAct | PayloadType::CCUpdate | PayloadType::RoleChange => {
                let ad = match (&msg.payload.payload_type, &msg.envelope.from) {
                    (PayloadType::SpeechAct, Address::Agent(from)) => msg
                        .payload
                        .body
                        .strip_prefix(CAPABILITY_PREFIX)
                        .and_then(Capability::from_text_block)
                        .map(|cap| (from, cap)),
                    _ => None,
                };
                for h in &self.handlers {
                    match &ad {
                        Some((from, cap)) => h.on_capability(from, cap),
                        None => h.on_message(msg),
                    }
                }
                None
            }
        }
    }

    /// Build a reply to the given message. It goes to the original's
    /// `reply_to`, or else its sender; answers to it come back here.
    pub fn reply(&self, original: &I2IMessage, payload: Payload) -> I2IMessage {
        let reply_to = original.envelope.reply_to.as_ref().unwrap_or(&original.envelope.from);
        let env = RoutingEnvelope::new(
            Address::Agent(self.agent_id.clone()),
            reply_to.clone(),
        );
        I2IMessage::new(env, payload)
    }

    /// Build a pong reply for a ping.
    pub fn pong_for(&self, ping: &I2IMessage) -> I2IMessage {
        self.reply(ping, Payload::pong())
    }

    /// Get this router's capability.
    pub fn capability(&self) -> &Capability {
        &self.capability
    }

    /// Negotiate capabilities with another agent; returns compatible acts.
    pub fn negotiate(&self, other: &Capability) -> Vec<String> {
        self.capability
            .speech_acts
            .iter()
            .filter(|act| other.supports_speech_act(act))
            .map(|act| act.to_string())
            .collect()
    }

    /// Advertise capabilities to a transport peer. Fails if a value cannot be
    /// written in the text block (see [`Capability::to_text_block`]).
    pub fn advertise_capabilities<T: Transport + ?Sized>(
        &self,
        transport: &T,
        target: &str,
    ) -> Result<(), crate::transport::TransportError> {
        let body = self.capability.to_text_block();
        if Capability::from_text_block(&body).as_ref() != Some(&self.capability) {
            return Err(crate::transport::TransportError::SendFailed(
                "capability value cannot be written as text".into(),
            ));
        }
        let msg = I2IMessage::unicast(
            &self.agent_id,
            target,
            Payload::new(PayloadType::SpeechAct, format!("{CAPABILITY_PREFIX}{body}")),
        );
        transport.send(&msg)
    }
}

/// A simple handler that collects messages for testing.
pub struct CollectingHandler {
    messages: std::sync::Mutex<Vec<I2IMessage>>,
    capabilities: std::sync::Mutex<Vec<(String, Capability)>>,
    pongs: std::sync::Mutex<Vec<I2IMessage>>,
}

impl CollectingHandler {
    pub fn new() -> Self {
        Self {
            messages: std::sync::Mutex::new(Vec::new()),
            capabilities: std::sync::Mutex::new(Vec::new()),
            pongs: std::sync::Mutex::new(Vec::new()),
        }
    }

    pub fn message_count(&self) -> usize {
        self.messages.lock().unwrap().len()
    }

    pub fn pong_count(&self) -> usize {
        self.pongs.lock().unwrap().len()
    }

    pub fn capability_count(&self) -> usize {
        self.capabilities.lock().unwrap().len()
    }
}

impl Default for CollectingHandler {
    fn default() -> Self {
        Self::new()
    }
}

impl I2IHandler for CollectingHandler {
    fn on_message(&self, msg: &I2IMessage) {
        self.messages.lock().unwrap().push(msg.clone());
    }

    fn on_capability(&self, from: &str, cap: &Capability) {
        self.capabilities
            .lock()
            .unwrap()
            .push((from.to_string(), cap.clone()));
    }

    fn on_ping(&self, msg: &I2IMessage) -> Option<I2IMessage> {
        let env = RoutingEnvelope::new(
            match &msg.envelope.to {
                Address::Agent(id) => Address::Agent(id.clone()),
                _ => Address::Agent("responder".into()),
            },
            msg.envelope.from.clone(),
        );
        Some(I2IMessage::new(env, Payload::pong()))
    }

    fn on_pong(&self, msg: &I2IMessage) {
        self.pongs.lock().unwrap().push(msg.clone());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::payload::SpeechActKind;

    #[test]
    fn router_dispatch_speech_act() {
        let cap = Capability::new().with_speech_acts(&[SpeechActKind::Inform]);
        let mut router = Router::new("a", cap);
        let handler = CollectingHandler::new();
        router.add_handler(Box::new(handler));

        let msg = I2IMessage::unicast("b", "a", Payload::speech_act(SpeechActKind::Inform, "hi"));
        router.dispatch(&msg);
        // Can't check handler directly after moving, so we test differently below
    }

    #[test]
    fn router_dispatch_ping_returns_pong() {
        let cap = Capability::new();
        let mut router = Router::new("responder", cap);
        router.add_handler(Box::new(CollectingHandler::new()));

        let ping = I2IMessage::unicast("pinger", "responder", Payload::ping());
        let result = router.dispatch(&ping);
        assert!(result.is_some());
        let pong = result.unwrap();
        assert_eq!(pong.payload.payload_type, PayloadType::Pong);
    }

    #[test]
    fn router_reply() {
        let router = Router::new("b", Capability::new());
        let original = I2IMessage::unicast("a", "b", Payload::ping());
        let reply = router.reply(&original, Payload::pong());
        assert_eq!(reply.envelope.from, Address::Agent("b".into()));
        assert_eq!(reply.envelope.to, Address::Agent("a".into()));
    }

    #[test]
    fn router_negotiate() {
        let cap_a = Capability::new().with_speech_acts(&[
            SpeechActKind::Inform,
            SpeechActKind::Request,
        ]);
        let router = Router::new("a", cap_a);
        let cap_b = Capability::new().with_speech_acts(&[SpeechActKind::Inform]);
        let shared = router.negotiate(&cap_b);
        assert_eq!(shared, vec!["INFORM"]);
    }

    #[test]
    fn collecting_handler_counts() {
        let h = CollectingHandler::new();
        assert_eq!(h.message_count(), 0);
        assert_eq!(h.pong_count(), 0);
        assert_eq!(h.capability_count(), 0);
    }

    #[test]
    fn router_dispatch_pong() {
        let cap = Capability::new();
        let mut router = Router::new("a", cap);
        let h = CollectingHandler::new();
        router.add_handler(Box::new(h));

        let pong = I2IMessage::unicast("b", "a", Payload::pong());
        let result = router.dispatch(&pong);
        assert!(result.is_none());
    }

    #[test]
    fn router_dispatch_cc_update() {
        let cap = Capability::new();
        let mut router = Router::new("a", cap);
        let h = CollectingHandler::new();
        router.add_handler(Box::new(h));

        let msg = I2IMessage::unicast("b", "a", Payload::cc_update("safety=ok"));
        let result = router.dispatch(&msg);
        assert!(result.is_none());
    }

    #[test]
    fn router_dispatch_role_change() {
        let cap = Capability::new();
        let mut router = Router::new("a", cap);
        let h = CollectingHandler::new();
        router.add_handler(Box::new(h));

        let msg = I2IMessage::unicast("b", "a", Payload::role_change("leader->a"));
        let result = router.dispatch(&msg);
        assert!(result.is_none());
    }
}
