# fleet-i2i-protocol

**Inter-agent messaging protocol. The nervous system of the SuperInstance fleet.**

I2I (Instance-to-Instance) is a text-based protocol for agents to exchange structured messages — speech acts, capability advertisements, role changes, and connectivity checks. It's email for agents: envelope-based routing, structured payloads, and async delivery.

## The Key Insight

Most agent communication frameworks use RPC or shared memory. I2I uses **bottles** — text-formatted messages inspired by SMTP/email headers. This means:

- **Human-readable**: Open any bottle in a text editor and understand exactly what's happening
- **Debuggable**: Dump the message log and grep for what you need
- **Transport-agnostic**: the messages are plain text. Only an in-memory transport is included; files, HTTP or sockets are yours to add
- **Speech-act aware**: Messages carry intent (inform, request, promise) — not just data

The Forgemaster and Oracle2 agents use this protocol to coordinate builds, exchange experiment results, and negotiate architecture decisions via text files in a shared directory.

## Install

```toml
[dependencies]
fleet-i2i-protocol = "0.2"
```

## Protocol Format

An I2I message looks like this:

```text
I2I/1.0
From: agent:forgemaster
To: agent:oracle2
Message-Id: bottle-20260608-001
Payload-Type: SPEECH_ACT

INFORM|The fleet build completed 42 crates.
```

Headers end at the first blank line; the rest is the body, kept byte for byte.
`Reply-To` is optional. Other headers are ignored and not kept.

## Quick Start

```rust
use fleet_i2i_protocol::*;

let payload = Payload::speech_act(SpeechActKind::Inform, "Build complete.");
let msg = I2IMessage::unicast("forgemaster", "oracle2", payload);

// Serialize to text, and parse it back
let text = msg.to_text();
assert_eq!(I2IMessage::from_text(&text).unwrap(), msg);
```

## Tutorial: Two Agents Talking

```rust
use fleet_i2i_protocol::*;
use std::sync::Arc;

let a = InMemoryTransport::new("agent_a");
let b = Arc::new(InMemoryTransport::new("agent_b"));
a.add_peer("agent_b".into(), b.clone());

let request = I2IMessage::unicast(
    "agent_a",
    "agent_b",
    Payload::speech_act(SpeechActKind::Request, "Run build wave 3"),
);
a.send(&request).unwrap();

let received = b.receive().unwrap().unwrap();
let router = Router::new("agent_b", Capability::new());
let reply = router.reply(
    &received,
    Payload::speech_act(SpeechActKind::Promise, "Wave 3 started."),
);
assert_eq!(reply.envelope.to, Address::Agent("agent_a".into()));
```

## Tutorial: Group Messaging

```rust
use fleet_i2i_protocol::*;
use std::sync::Arc;

let conductor = InMemoryTransport::new("conductor");
for name in ["builder_a", "builder_b"] {
    conductor.add_peer(name.into(), Arc::new(InMemoryTransport::new(name)));
    conductor.join_group("builders", name);
}

let update = I2IMessage::multicast("conductor", "builders", Payload::cc_update("threshold=0.95"));
conductor.multicast("builders", &update).unwrap();
conductor.broadcast(&update).unwrap();
// `any:builders` goes to one member
conductor.send(&I2IMessage::anycast("conductor", "builders", Payload::ping())).unwrap();
```

## Architecture

```text
fleet-i2i-protocol
├── src/
│   ├── lib.rs          # Module declarations + re-exports
│   ├── envelope.rs     # Address (Agent/Group/Any/All), RoutingEnvelope, RoutingMode
│   ├── payload.rs      # Payload types: SpeechAct, CCUpdate, RoleChange, Ping/Pong
│   ├── message.rs      # I2IMessage: envelope + payload, serialize/parse
│   ├── parser.rs       # Text format parser: I2I/1.0 header format
│   ├── capability.rs   # Capability advertisement: speech acts + CCs + roles
│   ├── handler.rs      # I2IHandler trait + Router for dispatch
│   └── transport.rs    # Transport trait + InMemoryTransport
├── examples/
│   └── basic.rs
└── Cargo.toml
```

### Message Flow

```text
Agent A                    Transport                    Agent B
  │                           │                           │
  ├── I2IMessage ──────────►  │                           │
  │   (envelope + payload)    │                           │
  │                           ├── route by Address ──────►│
  │                           │                           ├── I2IHandler.on_message()
  │                           │                           │
  │  ◄── Reply (Reply-To) ───┤                           │
  │                           │                           │
```

### Address Types

| Address | Routing | Example |
|---------|---------|---------|
| `Agent(id)` | Direct unicast | `agent:forgemaster` |
| `Group(name)` | Multicast to group | `group:builders` |
| `Any(group)` | Anycast (one member) | `any:builders` |
| `All` | Broadcast to everyone | `all` |

### Payload Types

| Type | Purpose | Example Body |
|------|---------|--------------|
| `SpeechAct` | Agent communication with intent | "INFORM\|Build complete" |
| `CCUpdate` | Commitment condition change | "threshold=0.95" |
| `RoleChange` | Role assignment | "role=build-agent" |
| `Ping`/`Pong` | Connectivity check | "" |

### Speech Acts

Following Speech Act Theory (Austin/Searle), messages carry **intent**:
- `Inform`: Share knowledge ("Build completed with 42 crates")
- `Request`: Ask for action ("Run build wave 3")
- `Promise`: Commit to future action ("Wave 3 will finish by midnight")
- `Declare`: Make something true ("This crate is now published")

## Ecosystem Role

I2I is the backbone of agent coordination in SuperInstance:
- **Forgemaster ↔ Oracle2**: Exchange build orders, experiment results, architecture bottles
- **Build agents**: Report build status, request work, declare completion
- **Spreadsheet cells**: Communicate via I2I for cross-cell coordination (UCAP protocol)
- **Fleet conductor**: Orchestrate build waves, monitor health, broadcast configuration

## Comparison

| Feature | fleet-i2i-protocol | A2A (Google) | MCP (Anthropic) |
|---------|-------------------|--------------|-----------------|
| Text-based protocol | ✅ | ❌ (HTTP/gRPC) | ❌ (JSON-RPC) |
| Human-readable | ✅ | ❌ | ⚠️ |
| Speech-act semantics | ✅ | ❌ | ❌ |
| Broadcast/Multicast | ✅ | ❌ | ❌ |
| Capability discovery | ✅ | ✅ | ✅ |
| In-memory transport | ✅ | ❌ | ❌ |
| File-based transport | ❌ (bring your own) | ❌ | ❌ |

## Version history

- 0.2.0: see CHANGELOG.md and crates.io.
- 0.1.0: see crates.io.

## License

MIT
