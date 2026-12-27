//! The entry of a sale: its `data`, and the walk over the sales.

use std::collections::HashMap;

use laravel::str::Uuid;
use serde_json::{Value, json};

use super::additions::Additions;
use super::check::{Checked, Ledger, found};
use super::entries::Slot;
use super::receipts::Receipts;
use crate::models::{ItemKind, Sale, SaleAddOn, SaleLine, SaleLinePart, ServicePhoto};
use crate::services::ledger::{Entry, unrecorded};

pub fn sale_data(
    sale: &Sale,
    lines: &[SaleLine],
    parts: &[SaleLinePart],
    add_ons: &[SaleAddOn],
    photos: &[ServicePhoto],
) -> Value {
    let mut parts = SaleLinePart::by_line(parts.to_vec());
    let mut add_ons = SaleAddOn::by_line(add_ons.to_vec());
    let mut row = |line: &SaleLine| {
        let parts = parts.remove(&line.id).unwrap_or_default();
        let add_ons = add_ons.remove(&line.id).unwrap_or_default();
        line_data(line, &parts, &add_ons, photos)
    };
    let mut data = sale_columns(sale);
    data["lines"] = lines.iter().map(&mut row).collect();
    data
}

fn sale_columns(sale: &Sale) -> Value {
    json!({
        "shift_id": sale.shift_id,
        "recorded_by": sale.recorded_by,
        "ts_ms": sale.ts_ms,
        "arrived_ms": sale.arrived_ms,
        "time_certain": sale.time_certain,
        "payment": sale.payment,
        "payment_version_id": sale.payment_version_id,
        "payment_ref": sale.payment_ref,
        "ref_source": sale.ref_source,
        "ref_read": sale.ref_read,
        "photo_sha256": sale.photo_sha256,
        "amount_read_minor": sale.amount_read_minor,
        "total_minor": sale.total_minor,
        "submit_key": sale.submit_key,
        "phone_id": sale.phone_id,
    })
}

/// The line of a package also has its parts, and one with add-ons has them. `photos` may have those of
/// other lines too.
fn line_data(
    line: &SaleLine,
    parts: &[SaleLinePart],
    add_ons: &[SaleAddOn],
    photos: &[ServicePhoto],
) -> Value {
    let mut data = json!({
        "line_no": line.line_no,
        "item_id": line.item_id,
        "item_name": line.item_name,
        "item_kind": line.item_kind,
        "quantity": line.quantity,
        "unit_price_minor": line.unit_price_minor,
        "line_total_minor": line.line_total_minor,
        "tracked": line.tracked,
        "asks_photo": line.asks_photo,
        "no_photo": line.no_photo,
        "photos": photo_data(photos, line.id, None),
    });
    tell_variant(&mut data, line.variant.as_deref());
    tell_queue(&mut data, line.queue_id);
    if line.item_kind == ItemKind::Package {
        data["parts"] = parts.iter().map(|p| part_data(p, photos)).collect();
    }
    if !add_ons.is_empty() {
        data["add_ons"] = add_ons.iter().map(add_on_data).collect();
    }
    data
}

/// What is sold without a variant looks as it did before there were any (025).
fn tell_variant(data: &mut Value, column: Option<&str>) {
    if let Some(column) = column {
        data["variant"] = serde_json::from_str(column).unwrap_or_else(|_| json!(column));
    }
}

/// Nor is a queue named where none is stored (028).
fn tell_queue(data: &mut Value, queue: Option<Uuid>) {
    if let Some(queue) = queue {
        data["queue_id"] = json!(queue);
    }
}

pub(super) fn add_on_data(add_on: &SaleAddOn) -> Value {
    let mut data = json!({
        "piece": add_on.piece,
        "place": add_on.place,
        "item_id": add_on.item_id,
        "item_name": add_on.item_name,
        "item_kind": add_on.item_kind,
        "quantity": add_on.quantity,
        "unit_price_minor": add_on.unit_price_minor,
        "tracked": add_on.tracked,
        "asks_photo": add_on.asks_photo,
        "no_photo": add_on.no_photo,
    });
    tell_variant(&mut data, add_on.variant.as_deref());
    tell_queue(&mut data, add_on.queue_id);
    data
}

fn part_data(part: &SaleLinePart, photos: &[ServicePhoto]) -> Value {
    let mut data = json!({
        "part_no": part.part_no,
        "item_id": part.item_id,
        "item_name": part.item_name,
        "item_kind": part.item_kind,
        "quantity": part.quantity,
        "unit_price_minor": part.unit_price_minor,
        "choice_name": part.choice_name,
        "tracked": part.tracked,
        "asks_photo": part.asks_photo,
        "no_photo": part.no_photo,
        "photos": photo_data(photos, part.sale_line_id, Some(part.id)),
    });
    tell_variant(&mut data, part.variant.as_deref());
    tell_queue(&mut data, part.queue_id);
    data
}

/// The photos of a line, or of a part of it: which pictures, not the pictures.
fn photo_data(photos: &[ServicePhoto], line: Uuid, part: Option<Uuid>) -> Value {
    let of_it = |p: &&ServicePhoto| p.sale_line_id == line && p.sale_part_id == part;
    let row = |p: &ServicePhoto| {
        json!({
            "piece": p.piece,
            "position": p.position,
            "sha256": p.sha256,
            "taken_ms": p.taken_ms,
        })
    };
    photos.iter().filter(of_it).map(row).collect()
}

/// Each sale with its lines, their parts and add-ons, and the photos it came with.
pub(super) async fn check(ledger: &mut Ledger) -> laravel::Result<Checked> {
    let mut lines: HashMap<Uuid, Vec<SaleLine>> = HashMap::new();
    for line in SaleLine::query().order_by(SaleLine::line_no).get().await? {
        lines.entry(line.sale_id).or_default().push(line);
    }
    let mut parts = SaleLinePart::by_line(SaleLinePart::query().get().await?);
    let mut add_ons = SaleAddOn::query().get().await?;
    let mut additions = Additions::read(&mut add_ons, lines.values().flatten()).await?;
    let mut add_ons = SaleAddOn::by_line(add_ons);
    let mut photos: HashMap<Uuid, Vec<ServicePhoto>> = HashMap::new();
    let taken = ServicePhoto::query().filter(ServicePhoto::change_id.is_null());
    let taken = taken
        .order_by(ServicePhoto::piece)
        .order_by(ServicePhoto::position);
    for photo in taken.get().await? {
        photos.entry(photo.sale_line_id).or_default().push(photo);
    }
    let mut receipts = Receipts::of_sales().await?;
    for sale in Sale::query().order_by(Sale::ts_ms).get().await? {
        let (slot, data) = (Slot::Sale(sale.id), sale_columns(&sale));
        let entry = found!(ledger.take("sales", sale.id, sale.shop_id, slot, &data));
        found!(additions.check(sale.id, &entry));
        found!(receipts.take(sale.id, None, &entry));
        let rows = lines.remove(&sale.id).unwrap_or_default();
        let mut listed = Vec::with_capacity(rows.len());
        for line in rows {
            let parts = parts.remove(&line.id).unwrap_or_default();
            if let Some(part) = parts.iter().find(|part| !names(&entry, &line, part)) {
                return Ok(Err(unrecorded("sale_line_parts", part.id)));
            }
            let add_ons = add_ons.remove(&line.id).unwrap_or_default();
            if let Some(add_on) = add_ons.iter().find(|a| !has(&entry, &line, a)) {
                return Ok(Err(unrecorded("sale_add_ons", add_on.id)));
            }
            let photos = photos.remove(&line.id).unwrap_or_default();
            let data = line_data(&line, &parts, &add_ons, &photos);
            if let Some(photo) = photos.iter().find(|p| !shows(&entry, &line, &parts, p)) {
                return Ok(Err(unrecorded("service_photos", photo.id)));
            }
            listed.push((line.id, data));
        }
        found!(entry.lists("lines", "line_no", "sale_lines", listed));
    }
    found!(receipts.left());
    let orphan = lines.into_values().flatten().next();
    Ok(orphan.map_or(Ok(()), |line| Err(unrecorded("sale_lines", line.id))))
}

/// Whether the entry of a sale has `part` in the package of `line`.
fn names(entry: &Entry, line: &SaleLine, part: &SaleLinePart) -> bool {
    let lines = entry.data["lines"].as_array().into_iter().flatten();
    let mut parts = lines
        .filter(|l| l["line_no"] == line.line_no)
        .filter_map(|l| l["parts"].as_array())
        .flatten();
    parts.any(|p| p["part_no"] == part.part_no)
}

/// Whether the entry of a sale has `add_on` with its single item of `line`.
fn has(entry: &Entry, line: &SaleLine, add_on: &SaleAddOn) -> bool {
    let lines = entry.data["lines"].as_array().into_iter().flatten();
    let mut add_ons = lines
        .filter(|l| l["line_no"] == line.line_no)
        .filter_map(|l| l["add_ons"].as_array())
        .flatten();
    add_ons.any(|a| a["piece"] == add_on.piece && a["item_id"] == json!(add_on.item_id))
}

/// Whether the entry of a sale has a photo in the place of `photo`, with `line` or one of its `parts`.
fn shows(entry: &Entry, line: &SaleLine, parts: &[SaleLinePart], photo: &ServicePhoto) -> bool {
    let lines = entry.data["lines"].as_array().into_iter().flatten();
    let mut lines = lines.filter(|l| l["line_no"] == line.line_no);
    let part = parts
        .iter()
        .find(|part| Some(part.id) == photo.sale_part_id);
    let has = |of: &Value| {
        let mut photos = of["photos"].as_array().into_iter().flatten();
        photos.any(|p| p["piece"] == photo.piece && p["position"] == photo.position)
    };
    lines.any(|line| match part {
        None => photo.sale_part_id.is_none() && has(line),
        Some(part) => {
            let mut parts = line["parts"].as_array().into_iter().flatten();
            parts.any(|p| p["part_no"] == part.part_no && has(p))
        }
    })
}
