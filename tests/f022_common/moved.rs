//! 026 lists what a sale was paid with among its payments, and the payments of a method on a page of
//! their own. Both answers are put in one form here, so that every figure is still compared.

use serde_json::{Map, Value, json};

/// What a payment says in both, and what a sale said before of a payment made at once.
const OF_A_PAYMENT: [&str; 10] = [
    "id",
    "ts_ms",
    "method",
    "reference",
    "ref_source",
    "ref_read",
    "photo",
    "old_details",
    "deleted_method",
    "amount",
];
const ONLY_OF_THE_PAYMENT: [&str; 9] = [
    "payment",
    "method",
    "reference",
    "ref_source",
    "ref_read",
    "photo",
    "receipt_amount",
    "old_details",
    "deleted_method",
];
/// What a method's payments had on their page before, and have now.
const OF_THE_PAGE: [&str; 11] = [
    "method",
    "attendant",
    "at_closing",
    "sales",
    "total",
    "filters",
    "payments",
    "totals",
    "methods",
    "fields",
    "within",
];

pub fn before(mut pages: Value) -> Value {
    let page = pages["gcash"].as_object_mut().unwrap();
    let payments: Value = page["sales"]
        .as_array()
        .unwrap()
        .iter()
        .map(|sale| match &sale["taken"] {
            Value::Null => at_once(sale),
            later => short(later),
        })
        .collect();
    let total = page["total"].clone();
    put(page, payments, total);
    each_sale(&mut pages, &|sale| {
        let at_once = (sale["payment"] != "later").then(|| at_once(&Value::from(sale.clone())));
        let later = sale["payments"].as_array().unwrap().iter().map(short);
        let payments = at_once.into_iter().chain(later).collect();
        sale.retain(|key, _| !ONLY_OF_THE_PAYMENT.contains(&key.as_str()));
        sale.insert("payments".into(), payments);
    });
    pages
}

pub fn now(mut pages: Value) -> Value {
    let page = pages["gcash"].as_object_mut().unwrap();
    let payments = page["payments"]["data"].as_array().unwrap();
    let payments = payments.iter().map(short).collect();
    let total = page["totals"]["methods"][0]["total"].clone();
    put(page, payments, total);
    each_sale(&mut pages, &|sale| {
        let payments = sale["payments"].as_array().unwrap();
        let payments = payments.iter().map(short).collect();
        sale.insert("payments".into(), payments);
    });
    pages
}

fn put(page: &mut Map<String, Value>, payments: Value, total: Value) {
    page.retain(|key, _| !OF_THE_PAGE.contains(&key.as_str()));
    page.insert("taken".into(), json!({ "all": payments, "total": total }));
}

fn at_once(sale: &Value) -> Value {
    let mut paid = sale.clone();
    paid["amount"] = sale["total"].clone();
    short(&paid)
}

fn short(payment: &Value) -> Value {
    let said = OF_A_PAYMENT.map(|key| (key.to_owned(), payment[key].clone()));
    Value::Object(said.into_iter().collect())
}

fn each_sale(value: &mut Value, change: &dyn Fn(&mut Map<String, Value>)) {
    match value {
        Value::Object(map) if map.contains_key("photo_changes") => change(map),
        Value::Object(map) => map.values_mut().for_each(|v| each_sale(v, change)),
        Value::Array(list) => list.iter_mut().for_each(|v| each_sale(v, change)),
        _ => {}
    }
}
