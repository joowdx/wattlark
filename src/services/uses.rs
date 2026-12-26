//! What a sale uses beside what it sells (027 research R5). `Uses.kt` and `lib/uses.ts` say the same;
//! `tests/fixtures/uses.json` holds all three to it.

use std::collections::HashMap;

use laravel::str::Uuid;

use crate::models::{LeftOut, Out, SoldItem, Use, Uses};

/// `units` of `product` that all of one item in a sale used.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Used {
    pub by: Uuid,
    /// The name of that item as it was sold.
    pub name: String,
    pub product: Uuid,
    pub units: i64,
}

/// What `sold` used, once for each item and product, in the order of the sale. `uses` has what each
/// item uses, and `left_out` what each package leaves out of its parts.
pub fn used(
    sold: &[SoldItem],
    uses: &HashMap<Uuid, Vec<Use>>,
    left_out: &HashMap<Uuid, Vec<Out>>,
) -> Vec<Used> {
    let mut all: Vec<Used> = Vec::new();
    for item in sold {
        let package = item.package.as_ref();
        let out = package.and_then(|package| left_out.get(&package.item_id));
        let left = |product| {
            let this = Out {
                part: item.item_id,
                product,
            };
            out.is_some_and(|out| out.contains(&this))
        };
        let of_item = uses.get(&item.item_id).into_iter().flatten();
        for one in of_item.filter(|one| !one.paused && !left(one.product)) {
            let units = one.amount * item.quantity;
            let mut same = all.iter_mut();
            match same.find(|used| used.by == item.item_id && used.product == one.product) {
                Some(used) => used.units += units,
                None => all.push(Used {
                    by: item.item_id,
                    name: item.name.clone(),
                    product: one.product,
                    units,
                }),
            }
        }
    }
    all
}

/// What `sold` used, by what was set at `ms`.
pub async fn at(sold: &[SoldItem], ms: i64) -> laravel::Result<Vec<Used>> {
    let uses = Uses::at(sold.iter().map(|item| item.item_id), ms).await?;
    let packages = sold.iter().filter_map(|item| item.package.as_ref());
    let left_out = LeftOut::at(packages.map(|package| package.item_id), ms).await?;
    let uses = uses.into_iter().map(|(item, uses)| (item, uses.items));
    let left_out = left_out.into_iter().map(|(item, out)| (item, out.items));
    Ok(used(sold, &uses.collect(), &left_out.collect()))
}
