//! The entry of a sale that adds to an order (024 research R6): the order, and the add-ons with the
//! numbers of the first sale's lines.

use std::collections::HashMap;

use laravel::str::Uuid;
use serde_json::{Value, json};

use super::check::Checked;
use super::sales::{add_on_data, sale_data};
use crate::models::{Order, OrderAddition, Sale, SaleAddOn, SaleLine};
use crate::services::ledger::{Entry, broken, unrecorded};

/// `lines` are those of the order's first sale.
pub fn addition_data(
    sale: &Sale,
    order: &Order,
    addition: &OrderAddition,
    lines: &[SaleLine],
    add_ons: &[SaleAddOn],
) -> Value {
    let numbers = lines.iter().map(|line| (line.id, line.line_no)).collect();
    let mut data = sale_data(sale, &[], &[], &[], &[]);
    data["order"] = order_data(order, addition);
    data["add_ons"] = add_ons.iter().map(|a| with_line(a, &numbers)).collect();
    data
}

fn order_data(order: &Order, addition: &OrderAddition) -> Value {
    let mut data = json!({ "id": order.id, "number": order.number });
    if let Some(reason) = addition.reason {
        data["reason"] = json!(reason);
    }
    data
}

fn with_line(add_on: &SaleAddOn, numbers: &HashMap<Uuid, i64>) -> Value {
    let mut data = add_on_data(add_on);
    data["line_no"] = json!(numbers.get(&add_on.sale_line_id));
    data
}

/// What was added to orders later, by sale.
pub(super) struct Additions {
    rows: HashMap<Uuid, OrderAddition>,
    orders: HashMap<Uuid, Order>,
    add_ons: HashMap<Uuid, Vec<SaleAddOn>>,
    numbers: HashMap<Uuid, i64>,
}

impl Additions {
    /// Takes the add-ons of the sales that add to an order out of `add_ons`.
    pub(super) async fn read<'a>(
        add_ons: &mut Vec<SaleAddOn>,
        lines: impl Iterator<Item = &'a SaleLine>,
    ) -> laravel::Result<Self> {
        let rows = OrderAddition::query().get().await?.into_iter();
        let rows: HashMap<Uuid, OrderAddition> = rows.map(|row| (row.sale_id, row)).collect();
        let orders = Order::query().filter(Order::id.is_in(rows.values().map(|r| r.order_id)));
        let orders = orders.get().await?.into_iter();
        let mut of_sale: HashMap<Uuid, Vec<SaleAddOn>> = HashMap::new();
        for add_on in add_ons.extract_if(.., |a| rows.contains_key(&a.sale_id)) {
            of_sale.entry(add_on.sale_id).or_default().push(add_on);
        }
        Ok(Self {
            orders: orders.map(|order| (order.id, order)).collect(),
            numbers: lines.map(|line| (line.id, line.line_no)).collect(),
            add_ons: of_sale,
            rows,
        })
    }

    /// Whether the `entry` of `sale` has the order and the add-ons that are stored, or neither.
    pub(super) fn check(&mut self, sale: Uuid, entry: &Entry) -> Checked {
        let Some(row) = self.rows.remove(&sale) else {
            return match entry.data["order"].is_null() {
                true => Ok(()),
                false => Err(broken(entry.id)),
            };
        };
        let recorded = entry.data["add_ons"].as_array();
        let mut recorded = recorded.cloned().unwrap_or_default();
        let place =
            |row: &Value| [&row["line_no"], &row["piece"], &row["place"]].map(Value::as_i64);
        let mut stored = Vec::new();
        for add_on in self.add_ons.remove(&sale).unwrap_or_default() {
            let data = with_line(&add_on, &self.numbers);
            if !recorded.iter().any(|r| place(r) == place(&data)) {
                return Err(unrecorded("sale_add_ons", add_on.id));
            }
            stored.push(data);
        }
        let order = self.orders.get(&row.order_id);
        if order.is_none_or(|order| entry.data["order"] != order_data(order, &row)) {
            return Err(unrecorded("order_additions", sale));
        }
        for list in [&mut recorded, &mut stored] {
            list.sort_by_key(place);
        }
        if recorded == stored {
            Ok(())
        } else {
            Err(broken(entry.id))
        }
    }
}
