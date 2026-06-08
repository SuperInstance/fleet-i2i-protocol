# fleet-i2i-protocol

[![crates.io](https://img.shields.io/crates/v/fleet-i2i-protocol.svg)](https://crates.io/crates/fleet-i2i-protocol)
[![docs.rs](https://docs.rs/fleet-i2i-protocol/badge.svg)](https://docs.rs/fleet-i2i-protocol)

Inter-Agent Interaction protocol — multicast messaging for fleet coordination.

## Problem

When multiple AI agents collaborate as a fleet, they need a **structured, lightweight protocol** to talk to each other. Raw JSON blobs over HTTP don't cut it — you need routing semantics (unicast, multicast, anycast, broadcast), typed payloads (speech acts, commitment-condition updates, role changes), and capability negotiation so agents know what each other can do before they interact.

Existing messaging protocols (AMQP, MQTT, NATS) solve transport but not **semantic interaction** — they don't know about speech acts, commitment conditions, or role-based addressing. I2I fills that gap.

## Insight

I2I treats agent communication as **speech act theory made wire-efficient**. Every message carries:
- A **routing envelope** with from/to/reply-to addressing
- A **payload type** drawn from a small, purpose-built taxonomy
- A **body** whose interpretation depends on the payload type

The text wire format is human-readable (like SMTP/HTTP headers), making debugging trivial. The same types also serialize to JSON via serde for structured interop.

## How It Works

### Wire Format

```
I2I/1.0
From: agent:alice
To: group:planners
Reply-To: agent:alice
Message-Id: a1b2c3d4
Payload-Type: SPEECH_ACT

INFORM|planning phase 2 complete
```

### Addressing Modes

| Mode | Address | Semantics |
|------|---------|-----------|
| Unicast | `agent:name` | One specific agent |
| Multicast | `group:name` | All members of a group |
| Anycast | `any:name` | Any one member of a group |
| Broadcast | `all` | Every reachable agent |

### Payload Types

- **SPEECH_ACT** — Inform, Request, Promise, Declare, Prohibit, Permit
- **CC_UPDATE** — Commitment-condition changes
- **ROLE_CHANGE** — Role assignment/revocation
- **PING / PONG** — Liveness checks

### Capability Negotiation

Agents advertise what speech acts they support, what CCs they track, and what roles they can fill. The `Capability` struct supports subset checks so you can determine compatibility before sending.

## Code

```rust
use fleet_i2i_protocol::*;

// Build a multicast speech act
let msg = I2IMessage::multicast(
    "coordinator",
    "workers",
    Payload::speech_act(SpeechActKind::Request, "execute plan beta"),
);

// Serialize to wire format
let wire = msg.to_text();

// Parse back
let parsed = I2IMessage::from_text(&wire).unwrap();
assert_eq!(parsed.envelope.routing_mode(), RoutingMode::Multicast);

// Capability negotiation
let cap_a = Capability::new()
    .with_speech_acts(&[SpeechActKind::Inform, SpeechActKind::Request])
    .with_roles(&["planner"]);

let cap_b = Capability::new()
    .with_speech_acts(&[SpeechActKind::Request])
    .with_roles(&["worker"]);

// Check if A can handle everything B needs
assert!(cap_a.is_compatible_with(&cap_b));
```

## Module Map

| Module | Responsibility |
|--------|---------------|
| `message` | `I2IMessage` — header, envelope + payload, text/JSON serialization |
| `envelope` | `RoutingEnvelope`, `Address`, `RoutingMode` — addressing and routing |
| `payload` | `PayloadType`, `SpeechActKind`, `Payload` — typed message bodies |
| `capability` | `Capability` — speech acts, CC values, roles, subset checks |
| `transport` | `Transport` trait + `InMemoryTransport` — send/receive/broadcast/multicast |
| `parser` | Text protocol parser — I2I/1.0 header → routing → payload → body |
| `handler` | `I2IHandler` trait + `Router` — dispatch, reply, negotiate, advertise |

## Design Decisions

1. **Text wire format, not binary** — Debuggability wins over micro-optimization for agent coordination. You can `nc` a port and read the messages.
2. **No unsafe** — Fleet coordination is a trust boundary. Pure Rust, auditable.
3. **serde-first types** — Every type derives `Serialize`/`Deserialize`. JSON interop is a first-class path, not an afterthought.
4. **Transport is a trait** — The `Transport` trait lets you swap in UDP, TCP, NATS, or in-memory without touching the protocol layer.
5. **Capability negotiation is structural** — Subset checks on speech acts and roles, not stringly-typed feature flags.
6. **UUID message IDs by default** — Every envelope gets a unique ID for tracing and dedup, but you can override with `with_message_id()`.

## Status

**v0.1.0** — Core protocol, parser, routing, capability negotiation, in-memory transport. 45 tests, clippy-clean.

## License

MIT
