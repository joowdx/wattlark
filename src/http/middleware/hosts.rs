use std::net::IpAddr;

use laravel::http::{Next, Request, Response, middleware};

/// Phones reach the server by its LAN address, which DHCP hands out, so a fixed host list can't
/// work. An IP literal can't be rebound through DNS, so it is trusted alongside `localhost` and
/// `APP_URL`'s host; every other name is refused, in every environment.
#[middleware]
pub async fn shop_hosts(request: Request, next: Next) -> laravel::Result<Response> {
    let host = request.host();
    if !is_trusted(&host, &laravel::config().app.url) {
        return Err(laravel::abort_with(400, "Bad request.")
            .context(format!("the host `{host}` isn't trusted")));
    }
    Ok(next.run(request).await)
}

fn is_trusted(host: &str, app_url: &str) -> bool {
    let bare = host.trim_start_matches('[').trim_end_matches(']');
    bare.parse::<IpAddr>().is_ok()
        || host.eq_ignore_ascii_case("localhost")
        || host.eq_ignore_ascii_case(host_of(app_url))
}

fn host_of(url: &str) -> &str {
    let authority = url.split_once("://").map_or(url, |(_, rest)| rest);
    let authority = authority.split(['/', '?', '#']).next().unwrap_or_default();
    match authority.rsplit_once(':') {
        Some((host, port)) if port.bytes().all(|b| b.is_ascii_digit()) => host,
        _ => authority,
    }
}

#[cfg(test)]
mod tests {
    use super::is_trusted;

    const APP_URL: &str = "http://wattlark.local:8720";

    #[test]
    fn lan_addresses_localhost_and_the_app_host_are_trusted() {
        for host in [
            "192.168.1.20",
            "127.0.0.1",
            "[::1]",
            "localhost",
            "wattlark.local",
        ] {
            assert!(is_trusted(host, APP_URL), "{host}");
        }
    }

    #[test]
    fn other_names_are_refused() {
        for host in [
            "evil.example",
            "192.168.1.20.nip.io",
            "x.wattlark.local",
            "",
        ] {
            assert!(!is_trusted(host, APP_URL), "{host}");
        }
    }
}
