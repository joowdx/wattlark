//! Plain QR codes drawn on the server as SVG, so nothing about them needs the internet (010 research
//! R3): for a phone to enrol. Payment codes have their own look in `payment_qr::drawing`.

use qrcode::QrCode;
use qrcode::render::svg;

pub fn svg(text: &str) -> String {
    QrCode::new(text.as_bytes())
        .map(|code| {
            code.render::<svg::Color<'_>>()
                .dark_color(svg::Color("#121212"))
                .light_color(svg::Color("#fff"))
                .min_dimensions(240, 240)
                .quiet_zone(true)
                .build()
        })
        .unwrap_or_default()
}
