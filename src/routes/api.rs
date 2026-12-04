use laravel::prelude::*;

use crate::http::handlers::api::{
    account_passwords, accounts, audit_entries, audit_verifications, events, health, machine_plugs,
    machines, plug_enablements, plug_scans, plugs, readings, sessions, setup, shop_statuses, shops,
};

pub fn routes(route: &mut Router) {
    route.post("/setup", setup::store);
    route.post("/login", sessions::store);
    route.post("/logout", sessions::destroy);
    route.get("/me", sessions::show);

    route.get("/shops", shops::index);
    route.post("/shops", shops::store);
    route.patch("/shops/{shop}", shops::update);

    route.get("/shops/{shop}/machines", machines::index);
    route.post("/shops/{shop}/machines", machines::store);
    route.patch("/machines/{machine}", machines::update);
    route.put("/machines/{machine}/device", machine_plugs::update);

    route.get("/shops/{shop}/accounts", accounts::index);
    route.post("/shops/{shop}/accounts", accounts::store);
    route.put("/accounts/{account}/password", account_passwords::update);

    route.post("/shops/{shop}/scan", plug_scans::store);
    route.get("/shops/{shop}/devices", plugs::index);
    route.post("/shops/{shop}/devices", plugs::store);
    route.post("/devices/{plug}/enable", plug_enablements::store);
    route.post("/devices/{plug}/disable", plug_enablements::destroy);

    route.get("/shops/{shop}/status", shop_statuses::show);
    route.get("/events", events::index);
    route.get("/readings", readings::index);

    route.get("/health", health::show);
    route.get("/audit", audit_entries::index);
    route.get("/audit/verify", audit_verifications::show);

    route.fallback(async || laravel::abort(404));
}
