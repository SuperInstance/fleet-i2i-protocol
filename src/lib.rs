#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeExamples;

pub mod envelope;
pub mod payload;
pub mod capability;
pub mod message;
pub mod parser;
pub mod transport;
pub mod handler;

pub use envelope::{Address, RoutingEnvelope, RoutingMode};
pub use payload::{Payload, PayloadType, SpeechActKind};
pub use capability::Capability;
pub use message::I2IMessage;
pub use transport::{Transport, InMemoryTransport};
pub use handler::{I2IHandler, Router};
