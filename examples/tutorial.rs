//! Tutorial: Complete I2I agent conversation
//!
//! Shows two agents setting up capabilities, exchanging messages,
//! and handling group communication.

use fleet_i2i_protocol::*;
use fleet_i2i_protocol::payload::{Payload, PayloadType, SpeechActKind};
use fleet_i2i_protocol::capability::Capability;
use fleet_i2i_protocol::handler::I2IHandler;

struct PrintHandler { name: String }

impl I2IHandler for PrintHandler {
    fn on_message(&self, msg: &I2IMessage) {
        println!("[{}] Received: {} — {}", 
            self.name,
            msg.envelope.from,
            msg.payload.body
        );
    }
    fn on_capability(&self, from: &str, _cap: &Capability) {
        println!("[{}] Capability from {}", self.name, from);
    }
    fn on_ping(&self, msg: &I2IMessage) -> Option<I2IMessage> {
        println!("[{}] Pong for {}", self.name, msg.envelope.from);
        Some(I2IMessage::new(
            RoutingEnvelope::new(
                msg.envelope.to.clone(),
                msg.envelope.from.clone(),
                RoutingMode::Direct,
            ),
            Payload::new(PayloadType::Pong, "pong"),
        ))
    }
    fn on_pong(&self, msg: &I2IMessage) {
        println!("[{}] Got pong from {}", self.name, msg.envelope.from);
    }
}

fn main() {
    println!("=== I2I Protocol Tutorial ===\n");

    // Step 1: Create transport
    let transport_a = InMemoryTransport::new("alice");
    let transport_b = InMemoryTransport::new("bob");
    transport_a.register_peer("bob", transport_b.clone());
    transport_b.register_peer("alice", transport_a.clone());

    // Step 2: Direct message
    println!("--- Direct Message ---");
    let msg = I2IMessage::new(
        RoutingEnvelope::new(
            Address::Agent("alice".into()),
            Address::Agent("bob".into()),
            RoutingMode::Direct,
        ),
        Payload::speech_act(SpeechActKind::Request, "Build spreadsheet-engine v0.2"),
    );
    
    println!("Alice sends: {}", msg.payload.body);
    println!("Serialized:\n{}\n", msg.to_text());
    
    transport_a.send(&msg).unwrap();
    let received = transport_b.receive().unwrap().unwrap();
    println!("Bob receives: {}\n", received.payload.body);

    // Step 3: Reply
    println!("--- Reply ---");
    let reply = I2IMessage::new(
        RoutingEnvelope::new(
            Address::Agent("bob".into()),
            Address::Agent("alice".into()),
            RoutingMode::Direct,
        ).with_reply_to(received.envelope.message_id.clone()),
        Payload::speech_act(SpeechActKind::Promise, "Starting now. ETA 5 min."),
    );
    transport_b.send(&reply).unwrap();
    let reply_received = transport_a.receive().unwrap().unwrap();
    println!("Alice gets reply: {}\n", reply_received.payload.body);

    // Step 4: Parse from text (the "bottle" format)
    println!("--- Text Format Parsing ---");
    let bottle = r#"I2I/1.0
From: agent:oracle2
To: agent:forgemaster
Message-Id: bottle-001
Payload-Type: SPEECH_ACT
Speech-Act: INFORM

Wave 3 complete. 15 crates, 0 failures."#;

    let parsed = parser::parse_message(bottle).unwrap();
    println!("Parsed message from: {}", parsed.envelope.from);
    println!("Speech act: {:?}", parsed.payload.speech_act);
    println!("Body: {}\n", parsed.payload.body);

    // Step 5: Capability advertisement
    println!("--- Capabilities ---");
    let cap = Capability::new()
        .with_speech_acts(&[SpeechActKind::Inform, SpeechActKind::Request])
        .with_cc_values(&["conservation_threshold", "build_priority"]);
    println!("Agent capabilities: {:?}\n", cap);

    // Step 6: Group communication
    println!("--- Group Messaging ---");
    transport_a.create_group("builders", &["alice", "bob"]);
    println!("Created group 'builders' with alice, bob");
    
    let group_msg = I2IMessage::new(
        RoutingEnvelope::new(
            Address::Agent("alice".into()),
            Address::Group("builders".into()),
            RoutingMode::Multicast,
        ),
        Payload::new(PayloadType::CCUpdate, "conservation_threshold=0.95"),
    );
    println!("Multicast to builders: {}\n", group_msg.payload.body);
}
