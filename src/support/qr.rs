//! Every QR code, to pay or to enrol a device, in the shop's own look (015 research R9): modules that
//! run into each other, green eyes, and Wattlark's mark in the middle, on white. The app's
//! `ui/pay/PaymentCode.kt` draws the same. Error correction H makes up for the modules under the mark.

use std::fmt::Write;

use qrcode::{Color, EcLevel, QrCode};

const DARK: &str = "#04210f";
const EYE: &str = "#16a34a";
const MARK: &str = "#111111";

/// The side of the whole picture, in units.
const SIZE: f64 = 1000.0;
/// White on every side, as a share of the picture: always more than the four modules a scanner needs.
const EDGE: f64 = 0.1;
/// The mark's width as a share of the code: about a twentieth of its area.
const MARK_WIDTH: f64 = 0.24;
/// The modules of an eye, on each side.
const EYE_MODULES: usize = 7;
/// The Split lark, as in `public/favicon.svg`: in a box of 64, where it just fits in the circle.
const LARK: &str = "M25.53 22.52 18.99 41.2h10.9L24.71 56H2ZM28 19a13 13 0 0 1 24.6-6L63 19.5 54 24v8a24 24 0 0 1-22.51 23.95L38.91 34.8H28Z";
const LARK_PLACE: &str = "translate(5.76 5.76) scale(0.82)";
const LARK_BOX: f64 = 64.0;

/// `text` as an SVG picture, empty when it is too long for a code.
pub fn svg(text: &str) -> String {
    QrCode::with_error_correction_level(text.as_bytes(), EcLevel::H)
        .map(|code| Drawing::of(&code).svg())
        .unwrap_or_default()
}

struct Drawing {
    dark: Vec<bool>,
    count: usize,
    /// The side of one module, in units.
    module: f64,
}

/// Which corners of a square are round: top left, top right, bottom right, bottom left.
type Corners = [bool; 4];

impl Drawing {
    fn of(code: &QrCode) -> Self {
        let count = code.width();
        Self {
            dark: code.to_colors().iter().map(|c| *c == Color::Dark).collect(),
            count,
            module: SIZE * (1.0 - 2.0 * EDGE) / count as f64,
        }
    }

    fn svg(&self) -> String {
        let mark = self.mark();
        let corner = (SIZE - mark) / 2.0;
        let scale = mark / LARK_BOX;
        format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {SIZE} {SIZE}"><path fill="#fff" d="M0 0H{SIZE}V{SIZE}H0Z"/><path fill="{DARK}" d="{}"/><path fill="{EYE}" fill-rule="evenodd" d="{}"/><path fill="{DARK}" d="{}"/><path fill="{MARK}" transform="translate({corner} {corner}) scale({scale:.4}) {LARK_PLACE}" d="{LARK}"/></svg>"##,
            self.modules(),
            self.eyes(|x, y, m| {
                square(x, y, 7.0 * m, 1.8 * m, [true; 4])
                    + &square(x + m, y + m, 5.0 * m, 0.8 * m, [true; 4])
            }),
            self.eyes(|x, y, m| square(x + 2.0 * m, y + 2.0 * m, 3.0 * m, 0.6 * m, [true; 4])),
        )
    }

    fn mark(&self) -> f64 {
        self.module * self.count as f64 * MARK_WIDTH
    }

    /// The modules outside the eyes and the mark. A corner is round where no neighbour touches it.
    fn modules(&self) -> String {
        let mut path = String::new();
        for (row, col) in self.places().filter(|(row, col)| self.shows(*row, *col)) {
            let up = row > 0 && self.shows(row - 1, col);
            let left = col > 0 && self.shows(row, col - 1);
            let (down, right) = (self.shows(row + 1, col), self.shows(row, col + 1));
            let round = [!up && !left, !up && !right, !down && !right, !down && !left];
            let (x, y) = (self.at(col), self.at(row));
            // A little too large, or a thin line shows between two modules.
            path += &square(x, y, self.module + 0.05, self.module / 2.0, round);
        }
        path
    }

    fn eyes(&self, draw: impl Fn(f64, f64, f64) -> String) -> String {
        let far = self.count - EYE_MODULES;
        [(0, 0), (0, far), (far, 0)]
            .map(|(row, col)| draw(self.at(col), self.at(row), self.module))
            .concat()
    }

    fn places(&self) -> impl Iterator<Item = (usize, usize)> + use<> {
        let count = self.count;
        (0..count).flat_map(move |row| (0..count).map(move |col| (row, col)))
    }

    fn shows(&self, row: usize, col: usize) -> bool {
        row < self.count
            && col < self.count
            && self.dark[row * self.count + col]
            && !self.in_eye(row, col)
            && !self.under_mark(row, col)
    }

    fn in_eye(&self, row: usize, col: usize) -> bool {
        let far = self.count - EYE_MODULES;
        (row < EYE_MODULES && (col < EYE_MODULES || col >= far))
            || (row >= far && col < EYE_MODULES)
    }

    fn under_mark(&self, row: usize, col: usize) -> bool {
        let from_centre = |place: usize| self.at(place) + self.module / 2.0 - SIZE / 2.0;
        from_centre(row).hypot(from_centre(col)) < self.mark() / 2.0 + self.module * 0.6
    }

    /// Where a row or a column begins.
    fn at(&self, place: usize) -> f64 {
        SIZE * EDGE + place as f64 * self.module
    }
}

/// A square with the corners in `round` rounded by `radius`, as path data.
fn square(x: f64, y: f64, side: f64, radius: f64, round: Corners) -> String {
    let (right, bottom) = (x + side, y + side);
    let [top_left, top_right, bottom_right, bottom_left] =
        round.map(|round| if round { radius } else { 0.0 });
    let mut path = String::new();
    let _ = write!(
        path,
        "M{:.2} {y:.2}H{:.2}{}V{:.2}{}H{:.2}{}V{:.2}{}Z",
        x + top_left,
        right - top_right,
        arc(top_right, right, y + top_right),
        bottom - bottom_right,
        arc(bottom_right, right - bottom_right, bottom),
        x + bottom_left,
        arc(bottom_left, x, bottom - bottom_left),
        y + top_left,
        arc(top_left, x + top_left, y),
    );
    path
}

/// A quarter of a circle to `x`, `y`; nothing for a corner that is not round.
fn arc(radius: f64, x: f64, y: f64) -> String {
    if radius == 0.0 {
        return String::new();
    }
    format!("A{radius:.2} {radius:.2} 0 0 1 {x:.2} {y:.2}")
}
