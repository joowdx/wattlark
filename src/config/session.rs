use laravel::config::session::Session;
use laravel::config::{self, Env};
use laravel::cookie::SameSite;

/// The owner's session cookie never leaves the site (compat.md §5).
#[config::section]
fn session(env: &Env) -> Session {
    Session {
        same_site: SameSite::Strict,
        ..Session::from_env(env)
    }
}
