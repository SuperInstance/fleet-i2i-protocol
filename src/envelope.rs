use serde::{Deserialize, Serialize};

/// Agent address — either a specific agent ID, a group, or a routing mode.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Address {
    /// Unicast: target a specific agent.
    Agent(String),
    /// Multicast: target a named group.
    Group(String),
    /// Anycast: deliver to any one member of a group.
    Any(String),
    /// Broadcast: deliver to all reachable agents.
    All,
}

impl std::fmt::Display for Address {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Address::Agent(id) => write!(f, "agent:{id}"),
            Address::Group(g) => write!(f, "group:{g}"),
            Address::Any(g) => write!(f, "any:{g}"),
            Address::All => write!(f, "all"),
        }
    }
}

impl std::str::FromStr for Address {
    type Err = EnvelopeError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s == "all" {
            return Ok(Address::All);
        }
        let (prefix, value) = s
            .split_once(':')
            .ok_or_else(|| EnvelopeError::InvalidAddress(s.to_string()))?;
        if value.is_empty() {
            return Err(EnvelopeError::InvalidAddress(s.to_string()));
        }
        match prefix {
            "agent" => Ok(Address::Agent(value.to_string())),
            "group" => Ok(Address::Group(value.to_string())),
            "any" => Ok(Address::Any(value.to_string())),
            _ => Err(EnvelopeError::InvalidAddress(s.to_string())),
        }
    }
}

/// Routing mode for a message.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum RoutingMode {
    Unicast,
    Multicast,
    Anycast,
    Broadcast,
}

/// Routing envelope: who sent it, who receives it, reply target, unique ID.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoutingEnvelope {
    pub from: Address,
    pub to: Address,
    pub reply_to: Option<Address>,
    pub message_id: String,
}

impl RoutingEnvelope {
    pub fn new(from: Address, to: Address) -> Self {
        Self {
            from,
            to,
            reply_to: None,
            message_id: uuid::Uuid::new_v4().to_string(),
        }
    }

    pub fn with_reply_to(mut self, addr: Address) -> Self {
        self.reply_to = Some(addr);
        self
    }

    pub fn with_message_id(mut self, id: impl Into<String>) -> Self {
        self.message_id = id.into();
        self
    }

    pub fn routing_mode(&self) -> RoutingMode {
        match &self.to {
            Address::Agent(_) => RoutingMode::Unicast,
            Address::Group(_) => RoutingMode::Multicast,
            Address::Any(_) => RoutingMode::Anycast,
            Address::All => RoutingMode::Broadcast,
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum EnvelopeError {
    #[error("invalid address: {0}")]
    InvalidAddress(String),
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::str::FromStr;

    #[test]
    fn address_roundtrip_agent() {
        let a = Address::Agent("bot-42".into());
        assert_eq!(Address::from_str(&a.to_string()).unwrap(), a);
    }

    #[test]
    fn address_roundtrip_group() {
        let a = Address::Group("planners".into());
        assert_eq!(Address::from_str(&a.to_string()).unwrap(), a);
    }

    #[test]
    fn address_roundtrip_any() {
        let a = Address::Any("workers".into());
        assert_eq!(Address::from_str(&a.to_string()).unwrap(), a);
    }

    #[test]
    fn address_broadcast() {
        assert_eq!(Address::from_str("all").unwrap(), Address::All);
        assert_eq!(Address::All.to_string(), "all");
    }

    #[test]
    fn address_invalid() {
        assert!(Address::from_str("bogus:nope").is_err());
    }

    #[test]
    fn routing_mode_detection() {
        let env = RoutingEnvelope::new(Address::Agent("a".into()), Address::Agent("b".into()));
        assert_eq!(env.routing_mode(), RoutingMode::Unicast);

        let env = RoutingEnvelope::new(Address::Agent("a".into()), Address::Group("g".into()));
        assert_eq!(env.routing_mode(), RoutingMode::Multicast);

        let env = RoutingEnvelope::new(Address::Agent("a".into()), Address::Any("g".into()));
        assert_eq!(env.routing_mode(), RoutingMode::Anycast);

        let env = RoutingEnvelope::new(Address::Agent("a".into()), Address::All);
        assert_eq!(env.routing_mode(), RoutingMode::Broadcast);
    }

    #[test]
    fn envelope_with_reply_to() {
        let env = RoutingEnvelope::new(Address::Agent("a".into()), Address::Agent("b".into()))
            .with_reply_to(Address::Agent("c".into()));
        assert_eq!(env.reply_to, Some(Address::Agent("c".into())));
    }

    #[test]
    fn envelope_custom_message_id() {
        let env = RoutingEnvelope::new(Address::Agent("a".into()), Address::Agent("b".into()))
            .with_message_id("fixed-id");
        assert_eq!(env.message_id, "fixed-id");
    }
}
