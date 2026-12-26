//! What a rebuild keeps and leaves out, as the owner reads it before saying yes.

use std::path::Path;

use crate::actions::rebuild::survey::{Device, Stock, Survey};
use crate::support::numbers::grouped;

pub fn lines(survey: &Survey, copy: &Path, now_ms: i64) -> laravel::Result<Vec<String>> {
    let shops: Vec<_> = survey.shops.iter().map(|shop| shop.name.as_str()).collect();
    let (kept, left) = (&survey.kept, &survey.left_out);
    let mut lines = vec![format!(
        "Kept:      {}, {}, {}, {}, {}, {}, {}",
        shops.join(", "),
        counted(kept.accounts, "account"),
        counted(survey.devices.len() as i64, "device"),
        counted(kept.machines, "machine"),
        counted(kept.meters, "meter"),
        counted(kept.items, "item"),
        counted(kept.payment_methods, "payment method"),
    )];
    lines.extend(stock(&survey.stock).map(|stock| format!("           Stock: {stock}")));
    lines.extend([
        format!(
            "Left out:  {}, {}{}, {}{}, {} to check,",
            counted(left.sales, "sale"),
            counted(left.orders, "order"),
            of_them(left.in_queue, "in the queue"),
            counted(left.shifts, "shift"),
            of_them(left.open_shifts, "open"),
            counted(left.to_check, "record"),
        ),
        "           photos of receipts and services, readings, cycles, the change history"
            .to_owned(),
    ]);
    let mut label = "Devices:";
    for shown in &survey.devices {
        lines.push(format!("{label:<11}{}", device(shown, now_ms)?));
        label = "";
    }
    lines.push(format!("Copy:      {}", copy.display()));
    Ok(lines)
}

/// Below zero cannot be carried over: stock starts with what is on the shelf.
fn stock(items: &[Stock]) -> Option<String> {
    let (below, on_hand): (Vec<_>, Vec<_>) = items.iter().partition(|stock| stock.units < 0);
    let on_hand: Vec<_> = on_hand
        .iter()
        .map(|stock| format!("{} {}", stock.item, number(stock.units)))
        .collect();
    let below: Vec<_> = below
        .iter()
        .map(|stock| format!("{}, was {}", stock.item, number(stock.units)))
        .collect();
    let set = (!below.is_empty()).then(|| format!("(set to 0: {})", below.join("; ")));
    let on_hand = (!on_hand.is_empty()).then(|| on_hand.join(", "));
    let shown: Vec<_> = on_hand.into_iter().chain(set).collect();
    (!shown.is_empty()).then(|| shown.join(" "))
}

fn device(device: &Device, now_ms: i64) -> laravel::Result<String> {
    let mut shown = vec![device.name.clone()];
    if device.removed {
        shown.push("removed".to_owned());
    } else {
        shown.push(match device.last_seen_ms {
            Some(_) => format!("last seen {}", device.last_seen(now_ms)?),
            None => "never seen".to_owned(),
        });
    }
    match (device.waiting, device.removed) {
        (0, true) => {}
        (0, false) => shown.push("nothing waiting".to_owned()),
        (waiting, _) => shown.push(format!("{} not sent", counted(waiting, "record"))),
    }
    shown.extend(missing(&device.missing));
    Ok(shown.join(", "))
}

/// `record 15 missing`, `records 3 to 17 and 20 missing`.
fn missing(ranges: &[(i64, i64)]) -> Option<String> {
    let shown: Vec<_> = ranges
        .iter()
        .map(|&(first, last)| match last - first {
            0 => first.to_string(),
            _ => format!("{first} to {last}"),
        })
        .collect();
    let records = match ranges {
        [] => return None,
        [(first, last)] if first == last => "record",
        _ => "records",
    };
    Some(format!("{records} {} missing", shown.join(" and ")))
}

fn of_them(count: i64, which: &str) -> String {
    match count {
        0 => String::new(),
        _ => format!(" ({} {which})", number(count)),
    }
}

fn counted(count: i64, one: &str) -> String {
    let ending = if count == 1 { "" } else { "s" };
    format!("{} {one}{ending}", number(count))
}

fn number(count: i64) -> String {
    let sign = if count < 0 { "-" } else { "" };
    format!("{sign}{}", grouped(count.unsigned_abs()))
}

#[cfg(test)]
mod tests {
    use super::{Stock, counted, missing, stock};

    #[test]
    fn it_counts_as_people_do() {
        assert_eq!(counted(0, "shift"), "0 shifts");
        assert_eq!(counted(1, "shift"), "1 shift");
        assert_eq!(counted(1204, "sale"), "1,204 sales");
    }

    #[test]
    fn it_names_the_records_that_are_missing() {
        assert_eq!(missing(&[]), None);
        assert_eq!(missing(&[(5, 5)]).unwrap(), "record 5 missing");
        assert_eq!(missing(&[(3, 17)]).unwrap(), "records 3 to 17 missing");
        let more = missing(&[(3, 17), (20, 20)]).unwrap();
        assert_eq!(more, "records 3 to 17 and 20 missing");
    }

    #[test]
    fn it_says_which_stock_starts_at_zero() {
        let units = |item: &str, units| Stock {
            item: item.to_owned(),
            units,
        };
        assert_eq!(stock(&[]), None);
        assert_eq!(stock(&[units("Ariel", 40)]).unwrap(), "Ariel 40");
        let both = [units("Ariel", 1040), units("Detergent", -2)];
        let shown = "Ariel 1,040 (set to 0: Detergent, was -2)";
        assert_eq!(stock(&both).unwrap(), shown);
        assert_eq!(
            stock(&[units("Detergent", -2)]).unwrap(),
            "(set to 0: Detergent, was -2)"
        );
    }
}
