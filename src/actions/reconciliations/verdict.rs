//! The verdict on one machine row (research R7), decided in the order of [`Verdict`].

use super::Verdict;

/// The verdict and, for a disagreement, by how many.
pub fn decide(sold: i64, counted: i64) -> (Verdict, Option<i64>) {
    match sold.cmp(&counted) {
        std::cmp::Ordering::Less => (Verdict::MoreCounted, Some(counted - sold)),
        std::cmp::Ordering::Greater => (Verdict::MoreSold, Some(sold - counted)),
        std::cmp::Ordering::Equal => (Verdict::Matches, None),
    }
}
