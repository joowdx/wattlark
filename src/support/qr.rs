//! QR codes drawn on the server as SVG, so enrolling a phone needs no internet (010 research R3).

use qrcode::QrCode;
use qrcode::render::svg;

pub fn svg(text: &str) -> String {
    QrCode::new(text.as_bytes())
        .map(|code| {
            code.render::<svg::Color<'_>>()
                .min_dimensions(240, 240)
                .quiet_zone(true)
                .build()
        })
        .unwrap_or_default()
}
