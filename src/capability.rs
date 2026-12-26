use serde::{Deserialize, Serialize};

use crate::payload::SpeechActKind;

/// Capability advertisement: what speech acts and CCs an agent supports.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Capability {
    pub speech_acts: Vec<SpeechActKind>,
    pub cc_values: Vec<String>,
    pub roles: Vec<String>,
}

impl Capability {
    pub fn new() -> Self {
        Self {
            speech_acts: Vec::new(),
            cc_values: Vec::new(),
            roles: Vec::new(),
        }
    }

    pub fn with_speech_acts(mut self, acts: &[SpeechActKind]) -> Self {
        self.speech_acts = acts.to_vec();
        self
    }

    pub fn with_cc_values(mut self, values: &[&str]) -> Self {
        self.cc_values = values.iter().map(|s| (*s).to_string()).collect();
        self
    }

    pub fn with_roles(mut self, roles: &[&str]) -> Self {
        self.roles = roles.iter().map(|s| (*s).to_string()).collect();
        self
    }

    pub fn supports_speech_act(&self, act: &SpeechActKind) -> bool {
        self.speech_acts.contains(act)
    }

    pub fn supports_role(&self, role: &str) -> bool {
        self.roles.iter().any(|r| r == role)
    }

    /// Check if another agent's capabilities are compatible (subset check).
    pub fn is_compatible_with(&self, other: &Capability) -> bool {
        other
            .speech_acts
            .iter()
            .all(|act| self.supports_speech_act(act))
    }

    /// Read a block written by [`to_text_block`](Self::to_text_block).
    /// Returns `None` for anything else.
    pub fn from_text_block(text: &str) -> Option<Self> {
        let mut lines = text.split('\n');
        if lines.next()? != "CAPABILITY {" {
            return None;
        }
        let mut list = |key: &str| -> Option<Vec<&str>> {
            let inner = lines
                .next()?
                .strip_prefix("  ")?
                .strip_prefix(key)?
                .strip_prefix(": [")?
                .strip_suffix(']')?;
            if inner.is_empty() {
                return Some(Vec::new());
            }
            Some(inner.split(", ").collect())
        };
        let acts = list("speech_acts")?;
        let cc = list("cc_values")?;
        let roles = list("roles")?;
        if lines.next()? != "}" || lines.next().is_some() {
            return None;
        }
        let plain =
            |v: &&str| !v.is_empty() && v.trim() == *v && !v.contains([',', '[', ']', '\r']);
        if !cc.iter().chain(&roles).all(plain) {
            return None;
        }
        let acts = acts
            .into_iter()
            .map(|a| {
                use SpeechActKind::*;
                [Inform, Request, Promise, Declare, Prohibit, Permit]
                    .into_iter()
                    .find(|k| k.to_string() == a)
            })
            .collect::<Option<Vec<_>>>()?;
        Some(
            Self::new()
                .with_speech_acts(&acts)
                .with_cc_values(&cc)
                .with_roles(&roles),
        )
    }

    /// Serialize to the text protocol CAPABILITY block format.
    /// Values holding commas, brackets, line breaks or edge spaces, and empty
    /// values, do not read back.
    pub fn to_text_block(&self) -> String {
        let mut lines = Vec::new();
        lines.push("CAPABILITY {".to_string());
        let acts: Vec<String> = self.speech_acts.iter().map(|a| a.to_string()).collect();
        lines.push(format!("  speech_acts: [{}]", acts.join(", ")));
        lines.push(format!("  cc_values: [{}]", self.cc_values.join(", ")));
        lines.push(format!("  roles: [{}]", self.roles.join(", ")));
        lines.push("}".to_string());
        lines.join("\n")
    }
}

impl Default for Capability {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capability_builder() {
        let cap = Capability::new()
            .with_speech_acts(&[SpeechActKind::Inform, SpeechActKind::Request])
            .with_cc_values(&["safety", "liveness"])
            .with_roles(&["planner", "worker"]);

        assert!(cap.supports_speech_act(&SpeechActKind::Inform));
        assert!(!cap.supports_speech_act(&SpeechActKind::Promise));
        assert!(cap.supports_role("planner"));
        assert!(!cap.supports_role("supervisor"));
    }

    #[test]
    fn capability_compatibility() {
        let full = Capability::new().with_speech_acts(&[
            SpeechActKind::Inform,
            SpeechActKind::Request,
            SpeechActKind::Promise,
        ]);
        let sub = Capability::new().with_speech_acts(&[SpeechActKind::Inform]);
        let sup = Capability::new().with_speech_acts(&[SpeechActKind::Declare]);

        assert!(full.is_compatible_with(&sub));
        assert!(!full.is_compatible_with(&sup));
    }

    #[test]
    fn capability_text_block() {
        let cap = Capability::new()
            .with_speech_acts(&[SpeechActKind::Inform])
            .with_roles(&["worker"]);

        let text = cap.to_text_block();
        assert!(text.contains("CAPABILITY {"));
        assert!(text.contains("INFORM"));
        assert!(text.contains("worker"));
        assert!(text.ends_with('}'));
    }

    #[test]
    fn capability_serde_roundtrip() {
        let cap = Capability::new()
            .with_speech_acts(&[SpeechActKind::Request])
            .with_cc_values(&["cc1"])
            .with_roles(&["r1"]);
        let json = serde_json::to_string(&cap).unwrap();
        let back: Capability = serde_json::from_str(&json).unwrap();
        assert_eq!(cap, back);
    }
}
