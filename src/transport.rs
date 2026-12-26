use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex};

use crate::envelope::Address;
use crate::message::I2IMessage;

/// Transport abstraction for sending/receiving I2I messages.
pub trait Transport: Send + Sync {
    fn send(&self, msg: &I2IMessage) -> Result<(), TransportError>;
    fn receive(&self) -> Result<Option<I2IMessage>, TransportError>;
    fn broadcast(&self, msg: &I2IMessage) -> Result<(), TransportError>;
    fn multicast(&self, group: &str, msg: &I2IMessage) -> Result<(), TransportError>;
}

#[derive(Debug, thiserror::Error)]
pub enum TransportError {
    #[error("send failed: {0}")]
    SendFailed(String),
    #[error("receive failed: {0}")]
    ReceiveFailed(String),
    #[error("not connected")]
    NotConnected,
}

/// In-memory transport for testing and local-only setups.
pub struct InMemoryTransport {
    inbox: Arc<Mutex<VecDeque<I2IMessage>>>,
    peers: Arc<Mutex<HashMap<String, Arc<InMemoryTransport>>>>,
    groups: Arc<Mutex<HashMap<String, Vec<String>>>>,
    agent_id: String,
}

impl InMemoryTransport {
    pub fn new(agent_id: &str) -> Self {
        Self {
            inbox: Arc::new(Mutex::new(VecDeque::new())),
            peers: Arc::new(Mutex::new(HashMap::new())),
            groups: Arc::new(Mutex::new(HashMap::new())),
            agent_id: agent_id.to_string(),
        }
    }

    pub fn agent_id(&self) -> &str {
        &self.agent_id
    }

    /// Register a peer transport.
    pub fn add_peer(&self, id: String, transport: Arc<InMemoryTransport>) {
        self.peers.lock().unwrap().insert(id, transport);
    }

    /// Register an agent as a member of a group.
    pub fn join_group(&self, group: &str, agent_id: &str) {
        let mut groups = self.groups.lock().unwrap();
        let members = groups.entry(group.to_string()).or_default();
        if !members.iter().any(|m| m == agent_id) {
            members.push(agent_id.to_string());
        }
    }

    /// Directly inject a message into the inbox.
    pub fn inject(&self, msg: I2IMessage) {
        self.inbox.lock().unwrap().push_back(msg);
    }

    pub fn inbox_len(&self) -> usize {
        self.inbox.lock().unwrap().len()
    }
}

impl Transport for InMemoryTransport {
    fn send(&self, msg: &I2IMessage) -> Result<(), TransportError> {
        let target_id = match &msg.envelope.to {
            Address::Agent(id) => id.clone(),
            // Anycast: the first member, in joining order, that is a peer.
            Address::Any(group) => {
                let groups = self.groups.lock().unwrap();
                let peers = self.peers.lock().unwrap();
                groups
                    .get(group)
                    .and_then(|m| m.iter().find(|id| peers.contains_key(*id)))
                    .cloned()
                    .ok_or_else(|| {
                        TransportError::SendFailed(format!("no reachable member: {group}"))
                    })?
            }
            _ => return Err(TransportError::SendFailed("use broadcast/multicast".into())),
        };
        let peers = self.peers.lock().unwrap();
        let peer = peers
            .get(&target_id)
            .ok_or_else(|| TransportError::SendFailed(format!("unknown agent: {target_id}")))?;
        peer.inject(msg.clone());
        Ok(())
    }

    fn receive(&self) -> Result<Option<I2IMessage>, TransportError> {
        let mut inbox = self.inbox.lock().unwrap();
        Ok(inbox.pop_front())
    }

    fn broadcast(&self, msg: &I2IMessage) -> Result<(), TransportError> {
        let peers = self.peers.lock().unwrap();
        for peer in peers.values() {
            peer.inject(msg.clone());
        }
        Ok(())
    }

    fn multicast(&self, group: &str, msg: &I2IMessage) -> Result<(), TransportError> {
        let groups = self.groups.lock().unwrap();
        let members = groups
            .get(group)
            .ok_or_else(|| TransportError::SendFailed(format!("unknown group: {group}")))?;
        let peers = self.peers.lock().unwrap();
        // Deliver to all members or to none.
        if let Some(missing) = members.iter().find(|id| !peers.contains_key(*id)) {
            return Err(TransportError::SendFailed(format!(
                "group member is not a peer: {missing}"
            )));
        }
        for member_id in members {
            peers[member_id].inject(msg.clone());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::payload::Payload;

    #[test]
    fn inmem_unicast() {
        let alice = Arc::new(InMemoryTransport::new("alice"));
        let bob = Arc::new(InMemoryTransport::new("bob"));
        alice.add_peer("bob".into(), bob.clone());

        let msg = I2IMessage::unicast("alice", "bob", Payload::ping());
        alice.send(&msg).unwrap();
        assert_eq!(bob.inbox_len(), 1);
    }

    #[test]
    fn inmem_broadcast() {
        let alice = Arc::new(InMemoryTransport::new("alice"));
        let bob = Arc::new(InMemoryTransport::new("bob"));
        let carol = Arc::new(InMemoryTransport::new("carol"));
        alice.add_peer("bob".into(), bob.clone());
        alice.add_peer("carol".into(), carol.clone());

        let msg = I2IMessage::broadcast("alice", Payload::ping());
        alice.broadcast(&msg).unwrap();
        assert_eq!(bob.inbox_len(), 1);
        assert_eq!(carol.inbox_len(), 1);
    }

    #[test]
    fn inmem_multicast() {
        let alice = Arc::new(InMemoryTransport::new("alice"));
        let bob = Arc::new(InMemoryTransport::new("bob"));
        let carol = Arc::new(InMemoryTransport::new("carol"));
        alice.add_peer("bob".into(), bob.clone());
        alice.add_peer("carol".into(), carol.clone());
        alice.join_group("planners", "bob");
        alice.join_group("planners", "carol");

        let msg = I2IMessage::multicast("alice", "planners", Payload::ping());
        alice.multicast("planners", &msg).unwrap();
        assert_eq!(bob.inbox_len(), 1);
        assert_eq!(carol.inbox_len(), 1);
    }

    #[test]
    fn inmem_receive_pops() {
        let t = InMemoryTransport::new("a");
        t.inject(I2IMessage::unicast("x", "a", Payload::ping()));
        assert!(t.receive().unwrap().is_some());
        assert!(t.receive().unwrap().is_none());
    }

    #[test]
    fn inmem_send_unknown_agent() {
        let alice = InMemoryTransport::new("alice");
        let msg = I2IMessage::unicast("alice", "nobody", Payload::ping());
        assert!(alice.send(&msg).is_err());
    }

    #[test]
    fn inmem_multicast_unknown_group() {
        let alice = InMemoryTransport::new("alice");
        let msg = I2IMessage::multicast("alice", "nope", Payload::ping());
        assert!(alice.multicast("nope", &msg).is_err());
    }
}
