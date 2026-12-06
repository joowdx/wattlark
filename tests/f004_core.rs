//! The pure reconciliation core (004): attribution, stretches, counts and verdicts, with no HTTP
//! and no database.

mod f003_common;
mod f004_common;

use app::actions::reconciliations::Period;
use app::http::resources::labels;
use app::models::{
    CatalogueItem, GapCause, ItemKind, Machine, Plug, ReconciliationInputs, SaleState,
};
use laravel::testing::prelude::*;

use f004_common::{assign, close_shift, kit, open_shift, sale};

#[test]
fn shop_wide_causes_are_the_three_server_side_ones() {
    let shop_wide: Vec<_> = [
        GapCause::ServerStopped,
        GapCause::ServerOffline,
        GapCause::RouterUnreachable,
        GapCause::PlugUnreachable,
        GapCause::PlugError,
        GapCause::AuthFailed,
        GapCause::PlugRestarted,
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
        &k.plugs[0],
        "12:00",
        Some("13:00"),
        GapCause::PlugUnreachable,
    )
    .await;

    let other = &k.p.other_shop;
    let theirs = Machine::factory().recycle(other).create().await.unwrap();
    let plug = Plug::factory().recycle(other).create().await.unwrap();
    assign(&theirs, &plug, k.at("08:00")).await;
    let shift = open_shift(other.id, &k.p.stranger, k.at("09:00")).await;
    let wash = CatalogueItem::factory()
        .recycle(other)
        .state(|i, _| i.name("Wash").kind(ItemKind::Washer))
        .priced(6_000, k.p.owner.id)
        .create()
        .await
        .unwrap();
    sale(&shift, &wash, Some(theirs.id), 2, k.at("09:20")).await;
    close_shift(&shift, k.at("17:00")).await;
    k.cycle(&theirs, "09:30", "10:10").await;
    k.unrecognised(&theirs, "11:00", "11:05").await;
    k.gap(&plug, "12:00", None, GapCause::PlugUnreachable).await;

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
        assert_eq!(inputs.lines.len(), 1);
        assert_eq!(inputs.cycles.len(), 1);
        assert_eq!(inputs.unrecognised.len(), 1);
        assert_eq!(inputs.events.len(), 1);
        assert!(inputs.lines.iter().all(|l| ours.contains(&l.machine_id)));
        assert!(inputs.cycles.iter().all(|c| ours.contains(&c.machine_id)));
        assert!(inputs.events.iter().all(|e| e.device_id != plug.id));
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
        "Cannot be checked: the plug could not see 1 h of this shift"
    );
    assert_eq!(
        labels::verdict(CannotCheck, None, hour + 20 * 60_000, "these days"),
        "Cannot be checked: the plug could not see 1 h 20 min of these days"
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
        Some("no plug fitted")
    );
    assert_eq!(
        labels::verdict_causes(NotMetered, false).as_deref(),
        Some("plug disabled for the whole period")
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
    assert_eq!(labels::stretch_cause(Cause::NoPlug), "No plug fitted");
    assert_eq!(labels::stretch_cause(Cause::PlugDisabled), "Plug disabled");
    assert_eq!(labels::stretch_cause(Cause::RelayOff), "Plug switched off");
    assert_eq!(
        labels::stretch_cause(Cause::ServerStopped),
        "Server was stopped"
    );
    assert_eq!(
        labels::stretch_cause(Cause::PlugUnreachable),
        "Plug not answering on the network"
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
