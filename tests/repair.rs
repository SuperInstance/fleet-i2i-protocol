use fleet_i2i_protocol::*;
use std::sync::Arc;

fn msg(from: &str, to: &str, body: &str) -> I2IMessage {
    I2IMessage::unicast(from, to, Payload::new(PayloadType::SpeechAct, body))
}

#[test]
fn a_reply_to_a_reply_goes_back_to_the_other_agent() {
    let a = Router::new("a", Capability::new());
    let b = Router::new("b", Capability::new());
    let first = msg("a", "b", "q");
    let second = b.reply(&first, Payload::new(PayloadType::SpeechAct, "r"));
    let third = a.reply(&second, Payload::new(PayloadType::SpeechAct, "s"));
    assert_eq!(third.envelope.to, Address::Agent("b".into()));
}

#[test]
fn messages_arrive_in_the_order_sent() {
    let t = InMemoryTransport::new("a");
    t.inject(msg("x", "a", "1"));
    t.inject(msg("x", "a", "2"));
    assert_eq!(t.receive().unwrap().unwrap().payload.body, "1");
}

#[test]
fn text_round_trip_keeps_every_byte() {
    // Fixed-seed random strings over the awkward characters.
    let alphabet = ['a', ' ', '\t', '\r', '\n', ':', '%', '2', '0', 'D', '\u{b}'];
    let mut seed = 7u64;
    let mut word = |min: usize| {
        let mut next = || {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            (seed >> 33) as usize
        };
        let n = min + next() % 8;
        (0..n)
            .map(|_| alphabet[next() % alphabet.len()])
            .collect::<String>()
    };
    for _ in 0..500 {
        let mut m = msg(&word(1), &word(1), &word(0));
        m.envelope.message_id = word(1);
        assert_eq!(I2IMessage::from_text(&m.to_text()).unwrap(), m);
    }
}

#[test]
fn repeated_headers_and_junk_are_errors() {
    let good = msg("a", "b", "x").to_text();
    let twice = good.replacen("To: agent:b", "To: agent:b\r\nTo: agent:c", 1);
    assert!(I2IMessage::from_text(&twice).is_err());
    let junk = good.replacen("To: agent:b", "To: agent:b\r\nno colon here", 1);
    assert!(I2IMessage::from_text(&junk).is_err());
    assert!("agent:".parse::<Address>().is_err());
}

#[test]
fn an_advertisement_reaches_on_capability() {
    let cap = Capability::new()
        .with_speech_acts(&[SpeechActKind::Inform, SpeechActKind::Permit])
        .with_roles(&["builder"]);
    let from = Router::new("a", cap);
    let t = InMemoryTransport::new("a");
    let b = Arc::new(InMemoryTransport::new("b"));
    t.add_peer("b".into(), b.clone());
    from.advertise_capabilities(&t, "b").unwrap();
    let got = b.receive().unwrap().unwrap();

    struct Seen(Arc<fleet_i2i_protocol::handler::CollectingHandler>);
    impl I2IHandler for Seen {
        fn on_message(&self, m: &I2IMessage) {
            self.0.on_message(m)
        }
        fn on_capability(&self, f: &str, c: &Capability) {
            self.0.on_capability(f, c)
        }
        fn on_ping(&self, _: &I2IMessage) -> Option<I2IMessage> {
            None
        }
        fn on_pong(&self, _: &I2IMessage) {}
    }
    let seen = Arc::new(fleet_i2i_protocol::handler::CollectingHandler::new());
    let mut router = Router::new("b", Capability::new());
    router.add_handler(Box::new(Seen(seen.clone())));
    router.dispatch(&got);
    assert_eq!(seen.capability_count(), 1);
}

#[test]
fn group_delivery_loses_and_doubles_nothing() {
    let t = InMemoryTransport::new("a");
    let b = Arc::new(InMemoryTransport::new("b"));
    t.add_peer("b".into(), b.clone());
    t.join_group("g", "b");
    t.join_group("g", "b");
    t.multicast("g", &msg("a", "b", "1")).unwrap();
    assert_eq!(b.inbox_len(), 1);
    let mut any = msg("a", "b", "2");
    any.envelope.to = Address::Any("g".into());
    t.send(&any).unwrap();
    assert_eq!(b.inbox_len(), 2);
    t.join_group("g", "missing");
    assert!(t.multicast("g", &msg("a", "b", "3")).is_err());
    assert_eq!(b.inbox_len(), 2);
}
