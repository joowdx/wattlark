//! A password held in memory. It has no `Debug`, `Display` or `Serialize`, so it cannot end up
//! in a log line or an API response by accident (FR-006, SC-005).
//!
//! ```compile_fail
//! let s = wattlark_core::Secret::new("hunter2hunter2".into());
//! println!("{:?}", s);
//! ```
//!
//! ```compile_fail
//! fn needs_serialize<T: serde::Serialize>(_: &T) {}
//! needs_serialize(&wattlark_core::Secret::new("hunter2hunter2".into()));
//! ```

#[derive(Clone)]
pub struct Secret(String);

impl Secret {
    pub fn new(value: String) -> Self {
        Self(value)
    }

    /// The only way to read the value: call sites are easy to grep.
    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl<'de> serde::Deserialize<'de> for Secret {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        String::deserialize(d).map(Secret)
    }
}
