//! The words of the change history (005 AS5-3).

use crate::models::{Asks, ItemKind, Running, SoldAs};

pub fn audit_entity(e: &str) -> &'static str {
    match e {
        "shop" => "Shop",
        "machine" => "Machine",
        "account" => "Account",
        "meter" => "Meter",
        "assignment" => "Meter on machine",
        "user" => "User",
        "profile" => "Machine profile",
        "item" => "Item",
        "shift" => "Shift",
        "sale" => "Sale",
        "void" => "Void",
        "phone" => "Device",
        "stock" => "Stock",
        "phone_record" => "Device record",
        "payment_method" => "Payment method",
        "order" => "Order",
        "queue_entry" => "Order step",
        "payment" => "Payment",
        "payment_undo" => "Payment undo",
        "service_photo" => "Photos",
        _ => "Record",
    }
}

pub fn audit_action(a: &str) -> &'static str {
    match a {
        "create" => "added",
        "enable" => "enabled",
        "disable" => "disabled",
        "set_password" => "password re-entered",
        "assign" => "put on",
        "unassign" => "taken off",
        "status_change" => "status changed",
        "address_change" => "address changed",
        "set_price" => "price changed",
        "set_parts" => "contents changed",
        "open" => "opened",
        "close" => "closed",
        "record" => "recorded",
        "request" => "requested",
        "approve" => "approved",
        "reject" => "rejected",
        "enrol" => "enrolled",
        "revoke" => "revoked",
        "stock_in" => "brought in",
        "write_off" => "written off",
        "count" => "counted",
        "reverse" => "reversed",
        "opening" => "started",
        "hold" => "held",
        "accept" => "accepted",
        "refuse" => "refused",
        "delete" => "deleted",
        "carry_over" => "carried over",
        _ => "changed",
    }
}

/// What was said about a machine that ran when a run was put in it (017).
pub fn said_of_running(stored: &str) -> Option<&'static str> {
    match serde_json::from_value(stored.into()).ok()? {
        Running::InIt => Some("already in it"),
        Running::Stopped => Some("it has stopped"),
    }
}

/// What a save did to the icon of a shop, said without the name of a field (020 data-model.md).
pub fn shop_icon(key: &str, value: &str) -> Option<&'static str> {
    Some(match (key, value) {
        ("icon", "added") => "icon added",
        ("icon", "changed") => "icon changed",
        ("icon", "removed") => "icon removed",
        ("icon_background", "white") => "icon background White",
        ("icon_background", "black") => "icon background Black",
        ("icon_background", "transparent") => "icon background Transparent",
        _ => return None,
    })
}

/// What an item asks for, as its form says it (021).
pub fn asks(asks: Asks) -> &'static str {
    match asks {
        Asks::No => "Don't ask",
        Asks::Optional => "Optional",
        Asks::Required => "Required",
    }
}

/// Where an item can be bought, as its form says it (024).
pub fn sold(sold: SoldAs) -> &'static str {
    match sold {
        SoldAs::Alone => "On its own",
        SoldAs::AddOn => "Add-on only",
        SoldAs::Choice => "Choice only",
        SoldAs::NotSold => "Not sold",
    }
}

/// The name of a field an entry holds.
/// The kinds as the buttons on Sale say them (028).
pub fn kinds_of(kind: ItemKind) -> &'static str {
    match kind {
        ItemKind::Washer => "Wash",
        ItemKind::Dryer => "Dry",
        ItemKind::Package => "Packages",
        ItemKind::Service => "Services",
        ItemKind::Product => "Products",
    }
}

pub fn audit_field(key: &str) -> String {
    match key {
        "asks_photo" => "photo".into(),
        "asks_name" => "name on the bag".into(),
        "lines" => "items".into(),
        "sold" => "Sold".into(),
        "one_only" => "One only".into(),
        "colour" => "color".into(),
        "contents" => "what is in it".into(),
        "previous_minor" => "was".into(),
        "counted_minor" => "cash counted".into(),
        "expected_minor" => "cash expected".into(),
        "gcash_minor" => "GCash".into(),
        "gcash_ref" => "GCash reference".into(),
        "delta" => "change".into(),
        "low_stock" => "low at".into(),
        "held_reason" => "why held".into(),
        "run_kind" => "machine".into(),
        "run_no" => "number".into(),
        "running" => "said".into(),
        "gap_threshold_s" => "seconds to a gap".into(),
        other => other.trim_end_matches("_minor").replace('_', " "),
    }
}
