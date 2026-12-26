//! What a receipt says against the payment it is for, as far as the two alone tell (026 research R7).
//! None when it cannot be said.

use crate::models::{PaymentCode, PaymentMethodVersion};
use crate::support::{shop_time, shown_account};

const MINUTE_MS: i64 = 60_000;
const LATEST_MS: i64 = 15 * MINUTE_MS;
const OLDEST_MS: i64 = 24 * 60 * MINUTE_MS;

/// Whether the receipt can have been paid to the account of `version`, the one the payment was made
/// with.
pub async fn account_fits(
    shown: &str,
    version: &PaymentMethodVersion,
) -> laravel::Result<Option<bool>> {
    let code = PaymentCode::of(version).await?;
    let account = version.account(code.as_ref());
    Ok(account.and_then(|account| shown_account::fits(shown, account)))
}

/// Whether a receipt of `day` and `time`, as printed, can be of a payment at `paid_ms`.
pub fn date_fits(
    day: &str,
    time: Option<&str>,
    paid_ms: i64,
    zone: &str,
) -> laravel::Result<Option<bool>> {
    let Some(time) = time else {
        let Some(day) = shop_time::date(day) else {
            return Ok(None);
        };
        let on = |ms| shop_time::day_of(ms, zone);
        return Ok(Some(
            (on(paid_ms - OLDEST_MS)?..=on(paid_ms)?).contains(&day),
        ));
    };
    // A receipt shows no seconds.
    let paid_ms = paid_ms - paid_ms.rem_euclid(MINUTE_MS);
    let read_ms = shop_time::local_ms(&format!("{day}T{time}"), zone);
    let fits = |ms: i64| (paid_ms - OLDEST_MS..=paid_ms + LATEST_MS).contains(&ms);
    Ok(read_ms.map(fits))
}
