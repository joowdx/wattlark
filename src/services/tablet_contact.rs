//! When the shop's tablets were away from the server, and what may still come from them (013
//! research R15).

use std::collections::{HashMap, HashSet};

use laravel::db;
use laravel::str::Uuid;

use crate::actions::is_late;
use crate::models::{Phone, PhoneSession, PhoneStretch, Sale, Shift};

const SHOWN: i64 = 10;

/// The tablets of `shop` that are offline and may still bring records: some wait on them, someone
/// is signed in, or a shift is open there.
pub async fn may_bring_more(shop: Uuid, now_ms: i64) -> laravel::Result<Vec<Phone>> {
    let phones = Phone::query()
        .filter(Phone::shop_id.eq(shop))
        .order_by(Phone::enrolled_ms)
        .get()
        .await?;
    let away: Vec<Phone> = phones
        .into_iter()
        .filter(|p| p.is_offline(now_ms))
        .collect();
    if away.is_empty() {
        return Ok(away);
    }
    let sessions = PhoneSession::query()
        .filter(PhoneSession::phone_id.is_in(away.iter().map(|p| p.id)))
        .filter(PhoneSession::ended_ms.is_null())
        .get()
        .await?;
    let shifts = Shift::all_open(shop).await?;
    let in_use: HashSet<Uuid> = sessions
        .iter()
        .map(|s| s.phone_id)
        .chain(shifts.iter().filter_map(|s| s.opened_phone_id))
        .collect();
    Ok(away
        .into_iter()
        .filter(|p| p.waiting > 0 || in_use.contains(&p.id))
        .collect())
}

/// The last times each tablet of `shop` was away, newest first.
pub async fn recent(shop: Uuid) -> laravel::Result<HashMap<Uuid, Vec<PhoneStretch>>> {
    let rows: Vec<PhoneStretch> = db::query!(
        "SELECT id, shop_id, phone_id, from_ms, to_ms FROM (
             SELECT id, shop_id, phone_id, from_ms, to_ms,
                    row_number() OVER (PARTITION BY phone_id ORDER BY from_ms DESC) AS place
             FROM phone_stretches WHERE shop_id = {shop}
         ) AS newest
         WHERE place <= {SHOWN} ORDER BY from_ms DESC"
    )
    .select_as()
    .await?;
    let mut recent: HashMap<Uuid, Vec<PhoneStretch>> = HashMap::new();
    for row in rows {
        recent.entry(row.phone_id).or_default().push(row);
    }
    Ok(recent)
}

/// A time a tablet of a shift was away during that shift.
pub struct Absence {
    pub phone_id: Uuid,
    pub from_ms: i64,
    pub to_ms: i64,
    /// The shift's sales made in that time, which arrived after it.
    pub late_sales: i64,
}

/// For each of `shifts`, when the tablets that opened it, closed it or sold in it were away.
pub async fn absences(shifts: &[Shift]) -> laravel::Result<HashMap<Uuid, Vec<Absence>>> {
    let sales = Sale::query()
        .filter(Sale::shift_id.is_in(shifts.iter().map(|s| s.id)))
        .filter(Sale::phone_id.is_not_null())
        .get()
        .await?;
    let mut tablets: HashMap<Uuid, HashSet<Uuid>> = HashMap::new();
    for shift in shifts {
        let own = [shift.opened_phone_id, shift.closed_phone_id];
        let own = own.into_iter().flatten();
        tablets.entry(shift.id).or_default().extend(own);
    }
    for sale in &sales {
        if let (Some(shift), Some(phone)) = (sale.shift_id, sale.phone_id) {
            tablets.entry(shift).or_default().insert(phone);
        }
    }
    let ids: HashSet<Uuid> = tablets.values().flatten().copied().collect();
    let first = shifts.iter().map(|s| s.opened_ms).min().unwrap_or(0);
    let stretches = PhoneStretch::query()
        .filter(PhoneStretch::phone_id.is_in(ids))
        .filter(PhoneStretch::to_ms.gt(first))
        .order_by(PhoneStretch::from_ms)
        .get()
        .await?;
    let of = |shift: &Shift| {
        let end = shift.closed_ms.unwrap_or(i64::MAX);
        let late_in = |stretch: &PhoneStretch| {
            let made = sales.iter().filter(|s| {
                s.shift_id == Some(shift.id)
                    && s.phone_id == Some(stretch.phone_id)
                    && (stretch.from_ms..=stretch.to_ms).contains(&s.ts_ms)
                    && is_late(s.ts_ms, s.arrived_ms)
            });
            made.count() as i64
        };
        stretches
            .iter()
            .filter(|s| tablets[&shift.id].contains(&s.phone_id))
            .filter(|s| s.from_ms < end && shift.opened_ms < s.to_ms)
            .map(|s| Absence {
                phone_id: s.phone_id,
                from_ms: s.from_ms,
                to_ms: s.to_ms,
                late_sales: late_in(s),
            })
            .collect()
    };
    Ok(shifts.iter().map(|s| (s.id, of(s))).collect())
}
