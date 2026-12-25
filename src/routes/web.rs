use laravel::auth::Authenticate;
use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::http::handlers::{
    account_passwords, accounts, attendant_passwords, attendants, audit_verifications,
    catalogue_items, code_trials, counters, held_decisions, held_records, home, item_sales,
    later_payments, machine_plugs, machine_readings, machine_reconciliations, machines,
    method_sales, no_shift_sales, order_names, order_steps, orders, payment_code_readings,
    payment_method_codes, payment_methods, payment_photos, payment_undo_decisions,
    payment_undo_requests, phone_enrolments, phones, plug_enablements, plug_scans, plugs, queues,
    receipt_photos, reconciliations, released_orders, sales, sessions, setup, shift_closings,
    shift_reconciliations, shifts, shop_events, shop_icons, shop_live_feeds, shop_statuses, shops,
    stock, stock_entries, stock_entry_reversals, system, unpaid_orders, void_decisions,
    void_requests,
};
use crate::http::middleware::{
    HandleInertiaRequests, audit_ok, enabled_only, loopback_only, owner_only, setup_done,
    setup_pending,
};

pub fn routes(route: &mut Router) {
    route.middleware(setup_pending).group(|route| {
        route.get("/setup", setup::show);
    });
    route
        .middleware((loopback_only, audit_ok, setup_pending))
        .group(|route| {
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
        .middleware((setup_done, Authenticate, enabled_only))
        .group(|route| {
            route.get("/", home::show);
            route.post("/logout", sessions::destroy);

            // The owner's (003 research R12); attendants use the app instead (010 FR-023).
            route.middleware(owner_only).group(|route| {
                route.get("/shops/{shop}/counter", counters::show);
                route.get("/shops/new", shops::create);
                route.get("/shops/{shop}/settings", shops::edit);
                route.get("/shops/{shop}/queue", queues::show);
                route.get("/shops/{shop}/released-orders", released_orders::index);
                route.get("/shops/{shop}/unpaid-orders", unpaid_orders::index);
                route.get("/orders/{order}", orders::show);
                route.get(
                    "/payments/{later_payment}/receipt-photo",
                    payment_photos::show,
                );
                route.get("/shops/{shop}/status", shop_statuses::show);
                route.get("/shops/{shop}/live", shop_live_feeds::show);
                route.get("/shops/{shop}/events", shop_events::index);
                route.get("/shops/{shop}/machines", machines::index);
                route.get(
                    "/shops/{shop}/machines/{machine}/readings",
                    machine_readings::index,
                );
                route.get("/shops/{shop}/attendants", attendants::index);
                route.get("/shops/{shop}/phones", phones::index);
                route.get("/shops/{shop}/items", catalogue_items::index);
                route.get("/shops/{shop}/payment-methods", payment_methods::index);
                route.get(
                    "/payment-methods/{payment_method}/sales",
                    method_sales::index,
                );
                route.post(
                    "/shops/{shop}/payment-code-readings",
                    payment_code_readings::store,
                );
                route.get(
                    "/payment-methods/{payment_method}/code",
                    payment_method_codes::show,
                );
                route.get(
                    "/payment-methods/{payment_method}/code-trial",
                    code_trials::show,
                );
                route.get("/sales/{sale}/receipt-photo", receipt_photos::show);
                route.get("/shops/{shop}/void-requests", void_requests::index);
                route.get("/shops/{shop}/held-records", held_records::index);
                route.get("/shops/{shop}/shifts", shifts::index);
                route.get("/shops/{shop}/no-shift-sales/{date}", no_shift_sales::show);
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
                route.get("/shops/{shop}/item-sales", item_sales::index);
                route.get("/shops/{shop}/stock", stock::index);
                route.get("/items/{catalogue_item}/stock", stock::show);
                route.get("/shops/{shop}/plugs", plugs::index);
                route.post("/shops/{shop}/scan", plug_scans::store);
                route.post("/plugs/{plug}/enable", plug_enablements::store);
                route.post("/plugs/{plug}/disable", plug_enablements::destroy);
                route.get("/system", system::show);
                route.post("/system/verify", audit_verifications::store);

                // Writes stop while the audit chain fails verification.
                route.middleware(audit_ok).group(|route| {
                    route.post("/shops/{shop}/sales", sales::store);
                    route.post("/shifts/{shift}/closing", shift_closings::store);
                    route.post("/sales/{sale}/void-requests", void_requests::store);
                    route.post("/orders/{order}/steps", order_steps::store);
                    route.put("/orders/{order}/name", order_names::update);
                    route.post("/orders/{order}/payments", later_payments::store);
                    route.post(
                        "/payments/{later_payment}/undo",
                        payment_undo_requests::store,
                    );
                    route.post(
                        "/payment-undo-requests/{payment_undo_request}/decision",
                        payment_undo_decisions::store,
                    );
                    route.post("/shops", shops::store);
                    route.patch("/shops/{shop}", shops::update);
                    route.post("/shops/{shop}/machines", machines::store);
                    route.patch("/machines/{machine}", machines::update);
                    route.put("/machines/{machine}/plug", machine_plugs::update);
                    route.post("/shops/{shop}/accounts", accounts::store);
                    route.put("/accounts/{account}/password", account_passwords::update);
                    route.post("/shops/{shop}/plugs", plugs::store);
                    route.post("/shops/{shop}/attendants", attendants::store);
                    route.patch("/users/{user}", attendants::update);
                    route.put("/users/{user}/password", attendant_passwords::update);
                    route.post("/shops/{shop}/phones/enrolments", phone_enrolments::store);
                    route.delete("/phones/{phone}", phones::destroy);
                    route.post("/shops/{shop}/stock-entries", stock_entries::store);
                    route.post(
                        "/stock-entries/{stock_entry}/reversal",
                        stock_entry_reversals::store,
                    );
                    route.post("/shops/{shop}/items", catalogue_items::store);
                    route.patch("/items/{catalogue_item}", catalogue_items::update);
                    route.post("/shops/{shop}/payment-methods", payment_methods::store);
                    route.patch("/payment-methods/{payment_method}", payment_methods::update);
                    route.delete(
                        "/payment-methods/{payment_method}",
                        payment_methods::destroy,
                    );
                    route.put(
                        "/payment-methods/{payment_method}/code",
                        payment_method_codes::update,
                    );
                    route.post(
                        "/payment-methods/{payment_method}/code-trial",
                        code_trials::store,
                    );
                    route.post(
                        "/void-requests/{void_request}/decision",
                        void_decisions::store,
                    );
                    route.post(
                        "/held-records/{phone_record}/decision",
                        held_decisions::store,
                    );
                });
            });
        });

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
