use laravel::auth::Authenticate;
use laravel::http::middleware::{PreventRequestForgery, Timeout};
use laravel::prelude::*;

use crate::http::handlers::{
    account_passwords, attendant_passwords, attendants, audit_verifications, catalogue_items,
    code_trials, counters, held_decisions, held_records, home, item_sales, item_variants,
    kind_orders, later_payments, machine_channels, machine_readings, machine_reconciliations,
    machines, meter_channels, meter_enablements, meter_networks, meter_passwords, meter_scans,
    meters, no_shift_sales, order_additions, order_names, order_photos, order_steps, orders,
    payment_code_readings, payment_method_codes, payment_methods, payment_photos,
    payment_undo_decisions, payment_undo_requests, payments_taken, phone_enrolments, phones,
    queue_orders, queues, receipt_photos, received_payments, reconciliations, released_orders,
    sales, service_photos, sessions, setup, shift_closings, shift_reconciliations, shifts,
    shop_events, shop_icons, shop_live_feeds, shop_queues, shop_statuses, shops, small_photos,
    smaller_photos, stock, stock_entries, stock_entry_reversals, system, unpaid_orders,
    void_decisions, void_requests,
};
use crate::http::middleware::{
    HandleInertiaRequests, audit_ok, enabled_only, owner_only, pages_for_guests, setup_done,
    setup_pending,
};

pub fn routes(route: &mut Router) {
    route.middleware(setup_pending).group(|route| {
        route.get("/setup", setup::show);
    });
    route.middleware((audit_ok, setup_pending)).group(|route| {
        route.post("/setup", setup::store);
    });
    route.middleware(setup_done).group(|route| {
        route.get("/login", sessions::create);
        route.post("/login", sessions::store);
    });

    // For guests too: the sign-in page shows it. It is no page, and no visit to the shop.
    route
        .get("/shops/{shop}/icon/{version}", shop_icons::show)
        .without_middleware::<HandleInertiaRequests>();

    route
        .middleware((setup_done, pages_for_guests, Authenticate, enabled_only))
        .group(|route| {
            route.get("/", home::show);
            route.post("/logout", sessions::destroy);
            // The policy answers an attendant as if there were no such photo.
            route.get("/photos/{service_photo}", service_photos::show);
            route.get("/photos/{service_photo}/small", small_photos::show);

            // The owner's (003 research R12); attendants use the app instead (010 FR-023).
            route.middleware(owner_only).group(|route| {
                route.get("/shops/{shop}/counter", counters::show);
                route.get("/shops/new", shops::create);
                route.get("/shops/{shop}/settings", shops::edit);
                route.get("/shops/{shop}/queue", queues::show);
                route.get("/shops/{shop}/released", released_orders::index);
                route.get("/shops/{shop}/unpaid", unpaid_orders::index);
                route.get("/orders/{order}", orders::show);
                route.get("/payments/{later_payment}/photo", payment_photos::show);
                route.get("/shops/{shop}/status", shop_statuses::show);
                route.get("/shops/{shop}/live", shop_live_feeds::show);
                route.get("/shops/{shop}/events", shop_events::index);
                route.get("/shops/{shop}/machines", machines::index);
                route.get(
                    "/shops/{shop}/machines/{machine}/readings",
                    machine_readings::index,
                );
                route.get("/shops/{shop}/attendants", attendants::index);
                route.get("/shops/{shop}/devices", phones::index);
                route.get("/shops/{shop}/prices", catalogue_items::index);
                route.get("/shops/{shop}/queues", shop_queues::index);
                route.get("/shops/{shop}/payments", payment_methods::index);
                route.get("/shops/{shop}/payments/taken", payments_taken::index);
                route.post("/shops/{shop}/codes", payment_code_readings::store);
                route.get("/methods/{payment_method}/code", payment_method_codes::show);
                route.get("/methods/{payment_method}/trial", code_trials::show);
                route.get("/sales/{sale}/photo", receipt_photos::show);
                route.get("/shops/{shop}/voids", void_requests::index);
                route.get("/shops/{shop}/held", held_records::index);
                route.get("/shops/{shop}/shifts", shifts::index);
                route.get("/shops/{shop}/counter/{date}", no_shift_sales::show);
                route.get("/shops/{shop}/reconciliations", reconciliations::index);
                route.get("/shifts/{shift}", shifts::show);
                route.get(
                    "/shifts/{shift}/reconciliation",
                    shift_reconciliations::show,
                );
                route.get(
                    "/machines/{machine}/reconciliation",
                    machine_reconciliations::show,
                );
                route.get("/shops/{shop}/items", item_sales::index);
                route.get("/shops/{shop}/stock", stock::index);
                route.get("/items/{catalogue_item}/stock", stock::show);
                route.get("/shops/{shop}/meters", meters::index);
                route.get("/shops/{shop}/scan", meter_scans::show);
                // The networks are searched one after another, about 3 seconds each.
                route
                    .post("/shops/{shop}/scan", meter_scans::store)
                    .middleware(Timeout::after(5.minutes()));
                route.post("/shops/{shop}/photos", smaller_photos::store);
                route.get("/system", system::show);
                route.post("/system/verify", audit_verifications::store);

                // Writes stop while the audit chain fails verification.
                route.middleware(audit_ok).group(|route| {
                    route.post("/shops/{shop}/sales", sales::store);
                    route.post("/shifts/{shift}/closing", shift_closings::store);
                    route.post("/sales/{sale}/voids", void_requests::store);
                    route.post("/orders/{order}/steps", order_steps::store);
                    route.post("/orders/{order}/photos", order_photos::store);
                    route.put("/orders/{order}/name", order_names::update);
                    route.post("/orders/{order}/payments", later_payments::store);
                    route.post("/orders/{order}/additions", order_additions::store);
                    route.put(
                        "/payments/taken/{payment}/received",
                        received_payments::update,
                    );
                    route.post(
                        "/payments/{later_payment}/undo",
                        payment_undo_requests::store,
                    );
                    route.post(
                        "/undos/{payment_undo_request}/decision",
                        payment_undo_decisions::store,
                    );
                    route.post("/shops", shops::store);
                    route.patch("/shops/{shop}", shops::update);
                    route.post("/shops/{shop}/machines", machines::store);
                    route.patch("/machines/{machine}", machines::update);
                    route.put("/machines/{machine}/channel", machine_channels::update);
                    route.put("/accounts/{account}/password", account_passwords::update);
                    route.post("/shops/{shop}/meters", meters::store);
                    route.put("/shops/{shop}/networks", meter_networks::update);
                    route.post("/meters/{meter}/enable", meter_enablements::store);
                    route.post("/meters/{meter}/disable", meter_enablements::destroy);
                    route.put("/meters/{meter}/password", meter_passwords::update);
                    route.put("/meters/{meter}/channels", meter_channels::update);
                    route.post("/shops/{shop}/attendants", attendants::store);
                    route.patch("/users/{user}", attendants::update);
                    route.put("/users/{user}/password", attendant_passwords::update);
                    route.post("/shops/{shop}/devices/enrolments", phone_enrolments::store);
                    route.delete("/devices/{phone}", phones::destroy);
                    route.post("/shops/{shop}/stock", stock_entries::store);
                    route.post(
                        "/entries/{stock_entry}/reversal",
                        stock_entry_reversals::store,
                    );
                    route.post("/shops/{shop}/prices", catalogue_items::store);
                    route.patch("/items/{catalogue_item}", catalogue_items::update);
                    route.delete("/items/{catalogue_item}", catalogue_items::destroy);
                    route.put("/items/{catalogue_item}/variants", item_variants::update);
                    route.put("/shops/{shop}/kinds/order", kind_orders::update);
                    route.post("/shops/{shop}/queues", shop_queues::store);
                    route.patch("/queues/{queue}", shop_queues::update);
                    route.delete("/queues/{queue}", shop_queues::destroy);
                    route.put("/shops/{shop}/queues/order", queue_orders::update);
                    route.post("/shops/{shop}/payments", payment_methods::store);
                    route.patch("/methods/{payment_method}", payment_methods::update);
                    route.delete("/methods/{payment_method}", payment_methods::destroy);
                    route.put(
                        "/methods/{payment_method}/code",
                        payment_method_codes::update,
                    );
                    route.post("/methods/{payment_method}/trial", code_trials::store);
                    route.post("/voids/{void_request}/decision", void_decisions::store);
                    route.post("/held/{phone_record}/decision", held_decisions::store);
                });
            });
        });

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
