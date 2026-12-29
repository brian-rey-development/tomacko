use sha1::{Digest, Sha1};
use uuid::Uuid;

/// A one-time value that lets the device prove it knows the password without
/// sending it.
#[derive(Debug)]
pub struct Challenge(String);

impl Challenge {
    pub fn random() -> Self {
        Self(Uuid::new_v4().simple().to_string())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn accepts(&self, password: &str, answer: &str) -> bool {
        let expected = Sha1::new()
            .chain_update(password)
            .chain_update(&self.0)
            .finalize();
        format!("{expected:x}") == answer
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_the_sha1_of_password_and_challenge() {
        let challenge = Challenge("c".to_owned());
        let sha1_of_abc = "a9993e364706816aba3e25717850c26c9cd0d89d";

        assert!(challenge.accepts("ab", sha1_of_abc));
        assert!(!challenge.accepts("other", sha1_of_abc));
        assert!(!challenge.accepts("ab", ""));
    }
}
