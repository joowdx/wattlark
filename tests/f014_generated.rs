//! 014 over generated days, stored and read back: a load marked every time matches wherever it was
//! sold, and a cycle nobody recorded always shows.

mod f003_common;
mod f004_common;
mod f014_days;

use app::actions::reconciliations::{MachineRow, Period, Verdict};
use f004_common::kit;
use f014_days::{DAY, MIN, checked, cycle, day, rows, whole};
use laravel::testing::prelude::*;
use rand::rngs::StdRng;
use rand::{RngExt, SeedableRng};

const DAYS: i64 = 6;

#[laravel::test]
async fn f014_sc004_every_load_marked_matches_in_whichever_shift(app: Application) {
    let k = kit(&app).await;
    let first = k.at("00:00");
    k.clock.advance((DAYS + 2) * DAY);
    let rng = &mut StdRng::seed_from_u64(14);
    let (mut sold, mut outside) = (0, 0);
    for n in 0..DAYS {
        let start = first + n * DAY;
        let shifts = day(&k, rng, start, |_| None).await;
        for shift in shifts {
            let r = checked(&k, Period::Shift(shift)).await;
            assert!(rows(&r).all(|r| r.verdict == Verdict::Matches), "{r:#?}");
        }
        let r = checked(&k, whole(start)).await;
        assert!(rows(&r).all(|r| r.verdict == Verdict::Matches), "{r:#?}");
        assert_eq!((r.waiting.washes, r.waiting.dries), (0, 0));
        sold += r.totals.sold;
        outside += r.no_shift.len();
    }
    assert!(sold > 40, "only {sold} loads");
    assert!(outside > 0, "none was washed after the last shift");
}

#[laravel::test]
async fn f014_sc005_a_cycle_nobody_recorded_always_shows(app: Application) {
    let k = kit(&app).await;
    let first = k.at("00:00");
    k.clock.advance((DAYS + 2) * DAY);
    let rng = &mut StdRng::seed_from_u64(41);
    for n in 0..DAYS {
        let start = first + n * DAY;
        day(&k, rng, start, |_| None).await;
        let machine = [&k.washer1, &k.washer2, &k.dryer1][rng.random_range(0..3)];
        let at = start + rng.random_range(7 * 60..22 * 60) * MIN;
        cycle(&k, machine, at, at + 30 * MIN).await;

        let r = checked(&k, whole(start)).await;
        let wrong: Vec<&MachineRow> = rows(&r).filter(|r| r.verdict != Verdict::Matches).collect();
        assert_eq!(wrong.len(), 1, "day {n}: {r:#?}");
        assert_eq!(wrong[0].machine.id, machine.id);
        assert_eq!(
            (wrong[0].verdict, wrong[0].by),
            (Verdict::MoreCounted, Some(1))
        );
    }
}
