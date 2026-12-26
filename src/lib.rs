#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeExamples;

pub mod capability;
pub mod envelope;
pub mod handler;
pub mod message;
pub mod parser;
pub mod payload;
pub mod transport;

pub use capability::Capability;
pub use envelope::{Address, RoutingEnvelope, RoutingMode};
pub use handler::{I2IHandler, Router};
pub use message::I2IMessage;
pub use payload::{Payload, PayloadType, SpeechActKind};
pub use transport::{InMemoryTransport, Transport};
