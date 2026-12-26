//! The verdict on one machine row, decided in the order of research R7.

use super::Verdict;

/// What a verdict is decided from: `sold`, the counted range `low..=high`, and whether the meter
/// could not see some of the period.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Facts {
    pub sold: i64,
    pub low: i64,
    pub high: i64,
    pub unknown: bool,
    pub not_metered: bool,
    pub not_validated: bool,
}

/// The verdict and, for a disagreement, by how many. "More counted" uses the lower bound so it
/// is never overstated, and stands even when the meter was blind for a while (FR-010).
pub fn decide(f: &Facts) -> (Verdict, Option<i64>) {
    if f.not_metered {
        (Verdict::NotMetered, None)
    } else if f.not_validated {
        (Verdict::NotValidated, None)
    } else if f.sold < f.low {
        (Verdict::MoreCounted, Some(f.low - f.sold))
    } else if f.unknown {
        (Verdict::CannotCheck, None)
    } else if f.sold > f.high {
        (Verdict::MoreSold, Some(f.sold - f.high))
    } else if f.low < f.high {
        (Verdict::Uncertain, None)
    } else {
        (Verdict::Matches, None)
    }
}
