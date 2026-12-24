//! Which shift a cycle belongs to, by when it started (research R3), and which shifts are checked as
//! one because they were open at the same time (013 research R13).

use std::collections::HashSet;

use laravel::str::Uuid;

use super::ShiftIn;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Attributed {
    /// `in_grace` when the cycle started after the shift closed, inside the grace window.
    Shift {
        id: Uuid,
        in_grace: bool,
    },
    NoShift,
}

impl ShiftIn {
    fn crosses(&self, other: &Self) -> bool {
        let end = |s: &Self| s.closed_ms.unwrap_or(i64::MAX);
        self.opened_ms < end(other) && other.opened_ms < end(self)
    }
}

/// `chosen` with every shift that was open at the same time as one of them, or as one of those: a
/// cycle cannot be told apart between them.
pub fn together(shifts: &[ShiftIn], mut chosen: HashSet<Uuid>) -> HashSet<Uuid> {
    loop {
        let (inside, outside): (Vec<_>, Vec<_>) =
            shifts.iter().partition(|s| chosen.contains(&s.id));
        let joined: Vec<Uuid> = outside
            .into_iter()
            .filter(|s| inside.iter().any(|i| i.crosses(s)))
            .map(|s| s.id)
            .collect();
        if joined.is_empty() {
            return chosen;
        }
        chosen.extend(joined);
    }
}

/// The shift open when the cycle started, else the shift that closed most recently if it closed
/// at most `grace_ms` before. A later shift's opening ends the earlier one's grace window.
pub fn attribute(started_ms: i64, shifts: &[ShiftIn], grace_ms: i64) -> Attributed {
    let open = shifts
        .iter()
        .filter(|s| s.opened_ms <= started_ms && s.closed_ms.is_none_or(|c| started_ms < c))
        .max_by_key(|s| s.opened_ms);
    if let Some(s) = open {
        return Attributed::Shift {
            id: s.id,
            in_grace: false,
        };
    }
    shifts
        .iter()
        .filter_map(|s| s.closed_ms.map(|c| (c, s.id)))
        .filter(|(closed, _)| *closed <= started_ms)
        .max_by_key(|(closed, _)| *closed)
        .filter(|(closed, _)| started_ms - closed <= grace_ms)
        .map_or(Attributed::NoShift, |(_, id)| Attributed::Shift {
            id,
            in_grace: true,
        })
}
