use laravel::auth::Authenticate;
use laravel::http::middleware::Timeout;
use laravel::prelude::*;

use crate::http::guards::{AttendantTokens, WatchingTokens};
use crate::http::handlers::api::attendant;
use crate::http::handlers::{payment_photos, shop_live_feeds};
use crate::http::middleware::{
    api_version, audit_ok, last_record, owner_exists, owner_only, server_time, supported_app,
};

use crate::http::handlers::api::{
    account_passwords, accounts, audit_entries, audit_verifications, events, health,
    machine_channels, machines, meter_channels, meter_enablements, meter_passwords, meter_scans,
    meters, readings, sessions, setup, shop_statuses, shops,
};

pub fn routes(route: &mut Router) {
    // The update of the app: open to an app that is refused below, and before enrolment (031 R4).
    route
        .prefix("/attendant/v1/app")
        .middleware((server_time, api_version, owner_exists))
        .group(|route| {
            route.get("/", attendant::app_offers::show);
            route.get("/{version}", attendant::app_packages::show);
        });

    // The attendant app, by device and session tokens (010 research R1, R8).
    route
        .prefix("/attendant/v1")
        .middleware((server_time, api_version, supported_app))
        .group(|route| {
            route.post("/enrolments", attendant::enrolments::store);
            route.post("/sessions", attendant::sessions::store);
            route.post("/sessions/resumed", attendant::resumed_sessions::store);
            route.post("/contact", attendant::contacts::store);
            route.post("/receipt-photos", attendant::receipt_photos::store);
            route.post("/service-photos", attendant::service_photos::store);
            route.middleware(audit_ok).group(|route| {
                route.post("/records", attendant::records::store);
            });
            route
                .middleware(Authenticate::via::<WatchingTokens>())
                .group(|route| {
                    route.get("/machine-states", attendant::machine_states::index);
                    route.get("/payment-methods", attendant::payment_methods::index);
                    route.get(
                        "/service-photos/{service_photo}",
                        attendant::service_photos::show,
                    );
                    route.get(
                        "/service-photos/{service_photo}/small",
                        attendant::small_photos::show,
                    );
                    route.middleware(last_record).group(|route| {
                        route.get("/queue", attendant::queue::show);
                        route.get("/released-orders", attendant::released_orders::index);
                    });
                });
            route
                .middleware(Authenticate::via::<AttendantTokens>())
                .group(|route| {
                    route.delete("/sessions/current", attendant::sessions::destroy);
                    route.get(
                        "/sales/{sale}/receipt-photo",
                        attendant::receipt_photos::show,
                    );
                    route.get(
                        "/payments/{later_payment}/receipt-photo",
                        payment_photos::show,
                    );
                    route.middleware((audit_ok, last_record)).group(|route| {
                        route.post("/order-numbers", attendant::order_numbers::store);
                    });
                    route.middleware(last_record).group(|route| {
                        route.get("/me", attendant::me::show);
                        route.get("/catalogue", attendant::catalogue::index);
                        route.get("/shop-icon/{version}", attendant::shop_icons::show);
                        route.get("/shifts/current", attendant::shifts::show);
                        route.get("/stock", attendant::stock::index);
                    });
                });
        });

    // The rest of the API is the owner's (003 research R12).
    route.middleware(owner_only).group(|route| {
        route.middleware(audit_ok).group(|route| {
            route.post("/setup", setup::store);
        });
        route.post("/login", sessions::store);
        route.post("/logout", sessions::destroy);
        route.get("/me", sessions::show);

        route.get("/shops", shops::index);
        route.get("/shops/{shop}/machines", machines::index);
        route.get("/shops/{shop}/accounts", accounts::index);
        route.get("/shops/{shop}/meters", meters::index);
        // As on the web: a scan of many networks takes longer than other requests.
        route
            .post("/shops/{shop}/scan", meter_scans::store)
            .middleware(Timeout::after(5.minutes()));

        // Configuration changes stop while the audit chain fails verification.
        route.middleware(audit_ok).group(|route| {
            route.post("/shops", shops::store);
            route.patch("/shops/{shop}", shops::update);
            route.post("/shops/{shop}/machines", machines::store);
            route.patch("/machines/{machine}", machines::update);
            route.put("/machines/{machine}/channel", machine_channels::update);
            route.put("/accounts/{account}/password", account_passwords::update);
            route.post("/shops/{shop}/meters", meters::store);
            route.post("/meters/{meter}/enable", meter_enablements::store);
            route.post("/meters/{meter}/disable", meter_enablements::destroy);
            route.put("/meters/{meter}/password", meter_passwords::update);
            route.put("/meters/{meter}/channels", meter_channels::update);
        });

        route.get("/shops/{shop}/status", shop_statuses::show);
        route.get("/shops/{shop}/live", shop_live_feeds::show);
        route.get("/events", events::index);
        route.get("/readings", readings::index);

        route.get("/health", health::show);
        route.get("/audit", audit_entries::index);
        route.get("/audit/verify", audit_verifications::show);
    });

    route.fallback(async || laravel::abort(404));
}
