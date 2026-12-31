//! The newest release of Wattlark that this server has heard of (031 R11). It only reads the public
//! list, at most once a day, and sends nothing about the shop. A shop without internet misses
//! nothing but the news.

use laravel::cache;
use laravel::http::client::{Client, reqwest};
use laravel::prelude::*;
use serde::Deserialize;

use crate::support::app_version::{SERVER, code_of};

const NEWEST: &str = "https://api.github.com/repos/joowdx/wattlark/releases/latest";
/// GitHub wants a name. This one tells it nothing about who asks.
const USER_AGENT: &str = "wattlark";
const ASKED: &str = "releases.asked";
const FOUND: &str = "releases.newest";

#[derive(Deserialize)]
struct Release {
    tag_name: String,
}

/// A release that is newer than this server.
pub async fn newer() -> laravel::Result<Option<String>> {
    let found: Option<String> = cache::get(FOUND).await?;
    Ok(found.filter(|name| code_of(name) > code_of(SERVER)))
}

/// Asks when the last time is a day ago. Marked before asking, so a failure waits a day too.
pub async fn look() -> laravel::Result<()> {
    if !cache::add(ASKED, true, 1.day()).await? {
        return Ok(());
    }
    match newest().await {
        Ok(name) => cache::put(FOUND, name, 30.days()).await?,
        Err(error) => tracing::info!(%error, "the list of releases was not read"),
    }
    Ok(())
}

async fn newest() -> laravel::Result<String> {
    let release: Release = Client::new()
        .timeout(10.seconds())
        .connect_timeout(10.seconds())
        .user_agent(USER_AGENT)
        .configure_transport(|http| http.redirect(reqwest::redirect::Policy::none()))
        .get(NEWEST)
        .ensure_successful()
        .await?
        .json()?;
    let name = release.tag_name.strip_prefix('v').unwrap_or_default();
    code_of(name).ok_or_else(|| std::io::Error::other("its name is no version"))?;
    Ok(name.to_owned())
}
