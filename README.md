# fleet-i2i-protocol

[![crates.io](https://img.shields.io/crates/v/fleet-i2i-protocol.svg)](https://crates.io/crates/fleet-i2i-protocol)
[![license: MIT](https://img.shields.io/badge/license-MIT-blue.svg)]()

**Inter-Agent Interaction protocol — multicast messaging for fleet coordination.**

## The Problem

When you have a fleet of AI agents coordinating in real-time, you need a messaging protocol that's lightweight, typed, and supports multiple routing patterns. JSON-over-HTTP is too heavy. Raw TCP is too low-level. You need something in between — a protocol where agents can unicast, multicast, broadcast, and anycast messages with typed payloads and capability negotiation.

## The Insight

Agent communication maps to four routing modes naturally:
- **Unicast** (agent → agent): Direct request/response
- **Multicast** (agent → group): Team coordination
- **Broadcast** (agent → all): Fleet-wide announcements
- **Anycast** (agent → any): Load-balanced dispatch

And agents need to advertise what they can do (capabilities) before accepting work. The I2I protocol makes both first-class.

## How It Works

```rust
use fleet_i2i_protocol::{I2IMessage, Address, PayloadType, RoutingEnvelope};

// Create a message
let msg = I2IMessage::unicast(
    "forgemaster",
    "oracle2",
    PayloadType::SpeechAct(SpeechActKind::Inform),
    "Build complete: 45 tests passing"
);

// Serialize to wire format
let text = msg.to_text();

// Parse from wire format
let parsed = I2IMessage::from_text(&text)?;
```

## Module Map

```
src/
├── message.rs     I2IMessage — header, routing, payload, body, serialization
├── envelope.rs    Address (Agent/Group/Any/All), RoutingEnvelope, RoutingMode auto-detection
├── payload.rs     PayloadType (SpeechAct/CCUpdate/RoleChange/Ping/Pong), SpeechActKind
├── capability.rs  Capability — speech_acts, cc_values, roles, subset compatibility
├── transport.rs   Transport trait + InMemoryTransport with peer registration
├── parser.rs      Text protocol parser: I2I/1.0 header → routing → payload → body
└── handler.rs     I2IHandler trait, Router (dispatch/reply/negotiate), CollectingHandler
```

## Design Decisions

**Text wire format**: The protocol is human-readable. You can `cat` a message and understand it. This matters for debugging fleet coordination issues.

**Capability negotiation**: Before agents work together, they advertise what speech acts they support. This prevents agents from sending messages that the receiver can't handle.

**In-memory transport included**: For testing and single-process fleets. Production fleets swap in UDP/WebSocket transports implementing the same `Transport` trait.

## Status

**v0.1.0 — Production-ready.** 45 tests, clippy clean. Published to crates.io.

## Install

```toml
[dependencies]
fleet-i2i-protocol = "0.1.0"
```

## License

MIT
