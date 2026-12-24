//! A one-time code to enrol a phone (010 AS7-1, research R3): shown once as text and as a QR code
//! carrying the address, the code and the certificate fingerprint.

use laravel::inertia;
use laravel::prelude::*;
use laravel::validation::ValidRequest;

use crate::actions::enrolments;
use crate::config::Wattlark;
use crate::http::handlers::phones::{fingerprint, index};
use crate::http::requests::phones::StoreEnrolmentCode;
use crate::http::resources::EnrolmentShown;
use crate::models::{Shop, User};
use crate::support::{now_ms, qr};

pub async fn store(
    Authenticated(owner): Authenticated<User>,
    shop: Shop,
    input: ValidRequest<StoreEnrolmentCode>,
) -> laravel::Result<Redirect> {
    let (code, shown) = enrolments::create(owner.id, shop.id, &input.phone_name, now_ms()).await?;
    let port = laravel::config::config().section::<Wattlark>().tls_port;
    let host = browsed_host(input.request());
    let link = format!(
        "wattlark://enrol?h={host}:{port}&c={shown}&p={}",
        fingerprint()?
    );
    inertia::flash(
        "enrolment",
        EnrolmentShown {
            phone_name: code.phone_name,
            code: shown,
            expires_ms: code.expires_ms,
            qr_svg: qr::svg(&link),
            link,
        },
    )?;
    Ok(redirect!(index, shop.id))
}

/// The address the owner reached this server at, which the phone on the same LAN can reach too.
fn browsed_host(request: &Request) -> String {
    let host = request.header("host").unwrap_or("localhost");
    match host.rsplit_once(':') {
        Some((name, port)) if port.chars().all(|c| c.is_ascii_digit()) => name.to_owned(),
        _ => host.to_owned(),
    }
}
