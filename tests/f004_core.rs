//! The pure reconciliation core (004): attribution, stretches, counts and verdicts, with no HTTP
//! and no database.

mod f003_common;
mod f004_common;

use app::actions::reconciliations::attribution::{Attributed, attribute};
use app::actions::reconciliations::{Period, ShiftIn};
use app::http::resources::labels;
use app::models::{
    CatalogueItem, GapCause, ItemKind, Machine, Meter, ReconciliationInputs, SaleState,
};
use laravel::str::Uuid;
use laravel::testing::prelude::*;

use f004_common::{assign, close_shift, kit, open_shift, sale};

#[test]
fn shop_wide_causes_are_the_three_server_side_ones() {
    let shop_wide: Vec<_> = [
        GapCause::ServerStopped,
        GapCause::ServerOffline,
        GapCause::RouterUnreachable,
        GapCause::MeterUnreachable,
        GapCause::MeterError,
        GapCause::AuthFailed,
        GapCause::MeterRestarted,
    ]
    .into_iter()
    .filter(|c| c.is_shop_wide())
    .collect();
    assert_eq!(
        shop_wide,
        [
            GapCause::ServerStopped,
            GapCause::ServerOffline,
            GapCause::RouterUnreachable
        ]
    );
}

#[laravel::test]
async fn f004_loader_reads_only_this_shop(app: Application) {
    let k = kit(&app).await;
    let s = k.shift(&k.p.ana, "09:00").await;
    k.sell(&s, &k.washer1, 1, "09:10").await;
    k.close(&s, "17:00").await;
    k.cycle(&k.washer1, "09:15", "09:55").await;
    k.unrecognised(&k.washer1, "11:00", "11:05").await;
    k.gap(
        &k.meters[0],
        "12:00",
        Some("13:00"),
        GapCause::MeterUnreachable,
    )
    .await;

    let other = &k.p.other_shop;
    let theirs = Machine::factory().recycle(other).create().await.unwrap();
    let meter = Meter::factory()
        .with_channels(1)
        .recycle(other)
        .create()
        .await
        .unwrap();
    assign(&theirs, &meter, k.at("08:00")).await;
    let shift = open_shift(other.id, &k.p.stranger, k.at("09:00")).await;
    let wash = CatalogueItem::factory()
        .recycle(other)
        .of(ItemKind::Washer)
        .state(|i, _| i.name("Wash"))
        .priced(6_000, k.p.owner.id)
        .create()
        .await
        .unwrap();
    sale(&shift, &wash, Some(theirs.id), 2, k.at("09:20")).await;
    close_shift(&shift, k.at("17:00")).await;
    k.cycle(&theirs, "09:30", "10:10").await;
    k.unrecognised(&theirs, "11:00", "11:05").await;
    k.gap(&meter, "12:00", None, GapCause::MeterUnreachable)
        .await;

    let grace = 15 * 60_000;
    for period in [
        Period::Shift(s.id),
        Period::Days {
            from_ms: None,
            to_ms: None,
            attendant: None,
        },
    ] {
        let inputs = ReconciliationInputs::load(k.p.shop.id, &period, grace, k.at("20:00"))
            .await
            .unwrap();
        let ours = [k.washer1.id, k.washer2.id, k.dryer1.id];
        assert_eq!(
            inputs.shifts.iter().map(|s| s.id).collect::<Vec<_>>(),
            [s.id]
        );
        assert_eq!(inputs.runs.len(), 1);
        assert_eq!(inputs.cycles.len(), 1);
        assert_eq!(inputs.unrecognised.len(), 1);
        assert_eq!(inputs.events.len(), 1);
        assert!(inputs.runs.iter().all(|r| ours.contains(&r.machine_id)));
        assert!(inputs.cycles.iter().all(|c| ours.contains(&c.machine_id)));
        assert!(inputs.events.iter().all(|e| e.meter_id != meter.id));
        assert_eq!(inputs.assignments.len(), 3);
        let mut machines: Vec<_> = inputs.machines.iter().map(|m| m.id).collect();
        machines.sort();
        let mut expected = ours.to_vec();
        expected.sort();
        assert_eq!(machines, expected);
        assert!(inputs.machines.iter().all(|m| m.validated));
    }
}

#[test]
fn verdict_words_come_from_the_spec() {
    use app::actions::reconciliations::Verdict::*;
    let hour = 3_600_000;
    let shift = "this shift";
    assert_eq!(labels::verdict(Matches, None, 0, shift), "Matches");
    assert_eq!(
        labels::verdict(MoreCounted, Some(1), 0, shift),
        "1 more counted than sold"
    );
    assert_eq!(
        labels::verdict(MoreSold, Some(2), 0, shift),
        "2 more sold than counted"
    );
    assert_eq!(
        labels::verdict(CannotCheck, None, hour, shift),
        "Cannot be checked: the meter could not see 1 h of this shift"
    );
    assert_eq!(
        labels::verdict(CannotCheck, None, hour + 20 * 60_000, "these days"),
        "Cannot be checked: the meter could not see 1 h 20 min of these days"
    );
    assert_eq!(labels::verdict(Uncertain, None, 0, shift), "Uncertain");
    assert_eq!(labels::verdict(NotMetered, None, 0, shift), "Not metered");
    assert_eq!(
        labels::verdict(NotValidated, None, 0, shift),
        "Count not validated"
    );
    assert_eq!(
        labels::verdict_causes(MoreCounted, false).as_deref(),
        Some("a possible unpaid run")
    );
    assert_eq!(
        labels::verdict_causes(MoreSold, false).as_deref(),
        Some("a machine fault, a customer who left, or a mistaken entry")
    );
    assert_eq!(
        labels::verdict_causes(NotMetered, true).as_deref(),
        Some("no meter fitted")
    );
    assert_eq!(
        labels::verdict_causes(NotMetered, false).as_deref(),
        Some("meter disabled for the whole period")
    );
    assert_eq!(labels::verdict_causes(Matches, false), None);
}

#[test]
fn the_counted_figure_says_at_least_or_a_range() {
    assert_eq!(labels::counted(3, 3, false), "3 counted");
    assert_eq!(labels::counted(2, 2, true), "at least 2 counted");
    assert_eq!(labels::counted(4, 3, false), "3 or 4 counted");
    assert_eq!(labels::counted(5, 3, false), "3 to 5 counted");
    assert_eq!(labels::counted(4, 3, true), "at least 3 counted");
}

#[test]
fn stretch_causes_flags_and_sale_states_have_words() {
    use app::actions::reconciliations::Cause;
    assert_eq!(labels::stretch_cause(Cause::NoMeter), "No meter fitted");
    assert_eq!(
        labels::stretch_cause(Cause::MeterDisabled),
        "Meter disabled"
    );
    assert_eq!(labels::stretch_cause(Cause::RelayOff), "Meter switched off");
    assert_eq!(
        labels::stretch_cause(Cause::ServerStopped),
        "Server was stopped"
    );
    assert_eq!(
        labels::stretch_cause(Cause::MeterUnreachable),
        "Meter not answering on the network"
    );
    assert_eq!(labels::sale_state(SaleState::VoidPending), "Void pending");
    assert_eq!(labels::sale_state(SaleState::Voided), "Voided");
    assert_eq!(labels::sale_state(SaleState::VoidRejected), "Void rejected");
    assert_eq!(labels::sale_state(SaleState::Recorded), "Recorded");
    assert_eq!(
        labels::cycle_flags(&["incomplete", "spans_gap"]).as_deref(),
        Some("Incomplete; Metering gap during the cycle")
    );
    assert_eq!(labels::cycle_flags(&[]), None);
    assert_eq!(
        labels::IN_GRACE,
        "Started after the close, counted in this shift"
    );
}

const MIN: i64 = 60_000;
const GRACE: i64 = 15 * MIN;

fn shift(opened: i64, closed: Option<i64>) -> ShiftIn {
    ShiftIn {
        id: laravel::str::uuid7(),
        opened_by: Uuid::nil(),
        opened_ms: opened * MIN,
        closed_ms: closed.map(|c| c * MIN),
    }
}

#[test]
fn a_cycle_starting_in_an_open_shift_is_that_shifts() {
    let a = shift(0, Some(60));
    let open = shift(100, None);
    let shifts = [a.clone(), open.clone()];
    assert_eq!(
        attribute(30 * MIN, &shifts, GRACE),
        Attributed::Shift {
            id: a.id,
            in_grace: false
        }
    );
    assert_eq!(
        attribute(0, &shifts, GRACE),
        Attributed::Shift {
            id: a.id,
            in_grace: false
        }
    );
    assert_eq!(
        attribute(500 * MIN, &shifts, GRACE),
        Attributed::Shift {
            id: open.id,
            in_grace: false
        }
    );
}

#[test]
fn the_grace_window_holds_exactly_grace_and_no_more() {
    let a = shift(0, Some(60));
    let shifts = [a.clone()];
    let in_grace = Attributed::Shift {
        id: a.id,
        in_grace: true,
    };
    assert_eq!(attribute(60 * MIN, &shifts, GRACE), in_grace);
    assert_eq!(attribute(60 * MIN + GRACE, &shifts, GRACE), in_grace);
    assert_eq!(
        attribute(60 * MIN + GRACE + 1, &shifts, GRACE),
        Attributed::NoShift
    );
}

#[test]
fn with_no_shift_open_or_closed_before_a_cycle_has_no_shift() {
    assert_eq!(attribute(5 * MIN, &[], GRACE), Attributed::NoShift);
    assert_eq!(
        attribute(5 * MIN, &[shift(10, Some(20))], GRACE),
        Attributed::NoShift
    );
}

#[test]
fn back_to_back_shifts_hand_over_at_the_next_opening() {
    let a = shift(0, Some(60));
    let b = shift(60, Some(120));
    let c = shift(125, None);
    let shifts = [c.clone(), a.clone(), b.clone()];
    assert_eq!(
        attribute(60 * MIN, &shifts, GRACE),
        Attributed::Shift {
            id: b.id,
            in_grace: false
        }
    );
    assert_eq!(
        attribute(59 * MIN, &shifts, GRACE),
        Attributed::Shift {
            id: a.id,
            in_grace: false
        }
    );
    assert_eq!(
        attribute(122 * MIN, &shifts, GRACE),
        Attributed::Shift {
            id: b.id,
            in_grace: true
        }
    );
    assert_eq!(
        attribute(125 * MIN, &shifts, GRACE),
        Attributed::Shift {
            id: c.id,
            in_grace: false
        }
    );
}
