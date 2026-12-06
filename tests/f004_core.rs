//! The pure reconciliation core (004): attribution, stretches, counts and verdicts, with no HTTP
//! and no database.

use app::models::GapCause;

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
