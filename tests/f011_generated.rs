//! 011 SC-002: whatever mix of sales the owner and the attendants make, each shift's expected cash
//! is its float plus the cash sold into it, to the centavo.

mod f011_common;

use app::models::{Outcome, Shift};
use f011_common::f010::f003::*;
use f011_common::owner_sells;
use laravel::testing::prelude::*;

/// A small repeatable generator.
struct Dice(u64);

impl Dice {
    fn roll(&mut self, sides: u64) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        (self.0 >> 33) % sides
    }
}

#[laravel::test]
async fn f011_sc002_every_shifts_expected_cash_adds_up(app: Application) {
    let p = pos().await;
    let items = [&p.wash, &p.dry, &p.detergent];
    let mut dice = Dice(0x5eed_2026_1224);
    let mut owner_sales = 0;
    for round in 0..4 {
        let user = if round % 2 == 0 { &p.ana } else { &p.ben };
        // Between shifts the owner's sale is in no drawer.
        let lines = [p.line(items[round % 3], 1).await];
        owner_sells(&app, &p, None, None, &lines).await;

        let shift = open_shift(&app, user, &p).await;
        let (mut cash, mut owner_cash) = (0, 0);
        for n in 0..8 {
            let item = items[dice.roll(3) as usize];
            let lines = [p.line(item, 1 + dice.roll(4) as i64).await];
            let reference = format!("GC2026{round}{n}");
            let gcash = (dice.roll(3) == 0).then_some(reference.as_str());
            let by_owner = dice.roll(2) == 0;
            let sale = if by_owner {
                owner_sales += 1;
                owner_sells(&app, &p, Some(&shift), gcash, &lines).await
            } else {
                sell(&app, user, &p, &shift, gcash, &lines).await
            };
            let voided = dice.roll(4) == 0;
            if voided {
                void(&p, &sale, Some(Outcome::Approve)).await;
            }
            if gcash.is_none() && !voided {
                cash += sale.total_minor;
                owner_cash += if by_owner { sale.total_minor } else { 0 };
            }
        }
        let expected = shift.float_minor + cash;
        let totals = Shift::totals(std::slice::from_ref(&shift)).await.unwrap()[&shift.id];
        assert_eq!(
            (totals.expected_minor, totals.owner_cash_minor),
            (expected, owner_cash),
            "open, round {round}"
        );
        phone::close(user, &shift, expected).await.unwrap();
        let closed = Shift::find_or_fail(shift.id).await.unwrap();
        assert_eq!(
            closed.expected_minor,
            Some(expected),
            "closed, round {round}"
        );
    }
    assert!((1..32).contains(&owner_sales), "both kinds were dealt");
}
