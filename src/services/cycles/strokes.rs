//! Readings into motor strokes (research R1, R2). Widths are mechanical: they tell a bump from a
//! tumble from a spin and never measure a phase.

use crate::models::WasherParams;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StrokeKind {
    Bump,
    Tumble,
    Spin,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stroke {
    /// First and last reading at or above `motor_w`.
    pub start_ms: i64,
    pub end_ms: i64,
    pub kind: StrokeKind,
}

#[derive(Clone, Copy, Debug)]
struct Building {
    start_ms: i64,
    last_ms: i64,
    readings: u32,
    at_spin_power: u32,
}

#[derive(Clone, Debug)]
pub struct StrokeBuilder {
    motor_w: f64,
    spin_w: f64,
    join_ms: i64,
    bump_max_ms: i64,
    spin_min_ms: i64,
    building: Option<Building>,
}

impl StrokeBuilder {
    pub fn new(p: &WasherParams) -> Self {
        Self {
            motor_w: p.motor_w,
            spin_w: p.spin_w,
            join_ms: p.stroke_join_ms,
            bump_max_ms: p.bump_max_ms,
            spin_min_ms: p.spin_min_ms,
            building: None,
        }
    }

    /// Feeds one reading. Returns the stroke this reading proves finished: one whose last motor
    /// reading is `stroke_join_ms` or more back, or is cut off by a gap.
    pub fn feed(&mut self, ts_ms: i64, power_w: f64, after_gap: bool) -> Option<Stroke> {
        let finished = match self.building {
            Some(b) if after_gap || ts_ms - b.last_ms >= self.join_ms => self.flush(),
            _ => None,
        };
        if power_w >= self.motor_w {
            let spin = u32::from(power_w >= self.spin_w);
            match &mut self.building {
                Some(b) => {
                    b.last_ms = ts_ms;
                    b.readings += 1;
                    b.at_spin_power += spin;
                }
                None => {
                    self.building = Some(Building {
                        start_ms: ts_ms,
                        last_ms: ts_ms,
                        readings: 1,
                        at_spin_power: spin,
                    });
                }
            }
        }
        finished
    }

    pub fn is_building(&self) -> bool {
        self.building.is_some()
    }

    /// Ends the stroke being built, if any.
    pub fn flush(&mut self) -> Option<Stroke> {
        let b = self.building.take()?;
        let width = b.last_ms - b.start_ms;
        // At least half the readings at spin power is a median at or above `spin_w`.
        let kind = if width < self.bump_max_ms {
            StrokeKind::Bump
        } else if width >= self.spin_min_ms && 2 * b.at_spin_power >= b.readings {
            StrokeKind::Spin
        } else {
            StrokeKind::Tumble
        };
        Some(Stroke {
            start_ms: b.start_ms,
            end_ms: b.last_ms,
            kind,
        })
    }
}
