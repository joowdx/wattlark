//! A package's money over the items in it (018 research R6): worked out, never stored.

/// `amount` split in proportion to `weights`, to the centavo. Each gets the whole centavos below
/// its share; those left go one each to the largest remainders, the first one first on a tie.
/// Weights that are all zero share alike.
pub fn shares(amount: i64, weights: &[i64]) -> Vec<i64> {
    if weights.is_empty() {
        return Vec::new();
    }
    let alike = vec![1; weights.len()];
    let weights = match weights.iter().any(|w| *w > 0) {
        true => weights,
        false => &alike,
    };
    let whole: i128 = weights.iter().map(|w| i128::from(*w)).sum();
    let parts = weights.iter().map(|w| i128::from(amount) * i128::from(*w));
    let (mut shares, remainders): (Vec<i64>, Vec<i128>) =
        parts.map(|p| ((p / whole) as i64, p % whole)).unzip();
    let left = amount - shares.iter().sum::<i64>();
    let mut by_remainder: Vec<usize> = (0..weights.len()).collect();
    by_remainder.sort_by_key(|i| std::cmp::Reverse(remainders[*i]));
    for i in by_remainder.into_iter().take(left as usize) {
        shares[i] += 1;
    }
    shares
}

#[cfg(test)]
mod tests {
    use super::shares;

    #[test]
    fn f018_as5_5_a_package_is_shared_by_its_items_own_prices() {
        let own = [6_000, 5_000, 1_500, 1_500, 6_000];
        assert_eq!(shares(18_000, &own), [5_400, 4_500, 1_350, 1_350, 5_400]);
    }

    #[test]
    fn f018_as5_5_centavos_left_over_go_to_the_largest_remainders() {
        assert_eq!(shares(100, &[1, 1, 1]), [34, 33, 33]);
        assert_eq!(shares(101, &[1, 1, 1]), [34, 34, 33]);
        // 14.28, 28.57 and 57.14: the second is the nearest to one more.
        assert_eq!(shares(100, &[1, 2, 4]), [14, 29, 57]);
    }

    #[test]
    fn f018_as5_5_items_that_cost_nothing() {
        assert_eq!(shares(100, &[0, 5]), [0, 100]);
        assert_eq!(shares(101, &[0, 0]), [51, 50]);
        assert_eq!(shares(0, &[3, 5]), [0, 0]);
        assert!(shares(100, &[]).is_empty());
    }
}
