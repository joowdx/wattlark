//! Use cases. Each runs in one transaction and appends its audit entry inside it. Handlers for
//! the API and the screens call the same action.

pub mod accounts;
pub mod machines;
pub mod plugs;
mod refusal;
pub mod shops;

pub use refusal::Refusal;
