//! The one-time code that proves that who sets up the server can read its output, which means SSH
//! access (023 FR-004). Only its hash is kept, in memory, so it ends when the server stops.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use crate::support::{sha256_hex, typed_code};

/// Empty until `serve` issues a code; while it is empty no code is right.
#[derive(Clone, Default)]
pub struct SetupCode(Arc<Mutex<Option<String>>>);

impl SetupCode {
    /// One whose code is known beforehand, for tests.
    pub fn known(code: &str) -> Self {
        Self(Arc::new(Mutex::new(Some(hash(code)))))
    }

    /// Makes a new code and ends the one before. It can be read only here.
    pub fn issue(&self) -> String {
        let code = typed_code::make();
        *self.current() = Some(hash(&code));
        code
    }

    pub fn matches(&self, typed: &str) -> bool {
        self.current().as_ref() == Some(&hash(typed))
    }

    fn current(&self) -> MutexGuard<'_, Option<String>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// What the server writes to its output for the person who sets it up. A machine can have several
/// addresses, so the server does not guess which one they will use.
pub fn announcement(code: &str, port: u16) -> String {
    format!(
        "
  SETUP CODE: {code}

  This server has no owner yet. Open http://<its IP address>:{port}/ in a browser on any machine of
  the shop's network and enter this code on the setup page. Each start makes a new code; only the newest one works.

"
    )
}

fn hash(code: &str) -> String {
    sha256_hex(typed_code::normalise(code).as_bytes())
}

#[cfg(test)]
mod tests {
    use super::SetupCode;

    #[test]
    fn without_a_code_nothing_is_right() {
        let codes = SetupCode::default();
        assert!(!codes.matches(""));
        assert!(!codes.matches("7K3M-Q2XD"));
    }

    #[test]
    fn a_new_code_ends_the_one_before() {
        let codes = SetupCode::default();
        let first = codes.issue();
        assert!(codes.matches(&first));
        let second = codes.issue();
        assert!(codes.matches(&second.to_lowercase()));
        assert!(!codes.matches(&first));
    }
}
