//! 009 R5: which gap causes are the server's own, so they make the shop notice.
use app::models::GapCause;

#[test]
fn only_the_servers_network_causes_are_server_side() {
    use GapCause::*;
    let server = [ServerOffline, RouterUnreachable];
    let meter = [
        ServerStopped,
        MeterUnreachable,
        MeterError,
        AuthFailed,
        MeterRestarted,
    ];
    assert!(server.iter().all(|c| c.is_server_side()));
    assert!(meter.iter().all(|c| !c.is_server_side()));
}
