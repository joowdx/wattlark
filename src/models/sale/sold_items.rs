//! What was really sold (018 research R1): a package gives its parts, any other line itself. What was
//! taken with a line comes after it (024).

use std::collections::{HashMap, HashSet};

use laravel::str::Uuid;

use super::shares::shares;
use super::{SaleLine, SaleLinePart};
use crate::models::queue::followed_in;
use crate::models::{Asks, ItemKind, MachineKind, NoPhoto, SaleAddOn, SoldVariant};

/// An item that left the shop's shelves or machines with a sale, alone or in a package.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SoldItem {
    /// The one that has its money.
    pub sale_id: Uuid,
    pub item_id: Uuid,
    pub name: String,
    /// Which one it was, of an item with variants (025).
    pub variant: Option<SoldVariant>,
    pub kind: ItemKind,
    /// In all, for every one of the package sold.
    pub quantity: i64,
    /// The line's amount, or its share of the package's.
    pub amount_minor: i64,
    pub package: Option<SoldPackage>,
    /// What it was taken with, for an add-on (024).
    pub taken_with: Option<TakenWith>,
    /// For an add-on, the line of what it was taken with.
    pub line_id: Uuid,
    pub line_no: i64,
    /// The part of the sale's line that it was.
    pub part_id: Option<Uuid>,
    pub part_no: Option<i64>,
    /// Whether it was a service followed in the queue (021).
    pub tracked: bool,
    /// Which queue it goes to, that of the shop's start included; None when it is not followed (028).
    pub queue_id: Option<Uuid>,
    /// As it was when it was sold (021).
    pub asks_photo: Asks,
    /// Why it has no photo although one was required (021).
    pub no_photo: Option<NoPhoto>,
}

/// The package that an item was in: a line of the sale.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SoldPackage {
    pub item_id: Uuid,
    pub name: String,
    pub quantity: i64,
}

/// The single item that an add-on was taken with: one of the line's.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TakenWith {
    /// The add-on's own row.
    pub add_on_id: Uuid,
    pub item_id: Uuid,
    pub name: String,
    /// From 1, up to the line's quantity.
    pub piece: i64,
    pub pieces: i64,
}

impl SoldItem {
    /// What each of `sales` sold, by line and then by part, with a fixed number of queries.
    pub async fn of_sales(
        sales: impl IntoIterator<Item = Uuid>,
    ) -> laravel::Result<HashMap<Uuid, Vec<Self>>> {
        let sales: HashSet<Uuid> = sales.into_iter().collect();
        let lines = SaleLine::query().filter(SaleLine::sale_id.is_in(sales.iter().copied()));
        let mut lines = lines.get().await?;
        let parts = SaleLinePart::of(&lines).await?;
        let add_ons = SaleAddOn::of(sales.iter().copied()).await?;
        // What was added to an order later was taken with a line of another sale.
        let known: HashSet<Uuid> = lines.iter().map(|l| l.id).collect();
        let others = add_ons.iter().map(|a| a.sale_line_id);
        let others: HashSet<Uuid> = others.filter(|line| !known.contains(line)).collect();
        if !others.is_empty() {
            let others = SaleLine::query().filter(SaleLine::id.is_in(others));
            lines.extend(others.get().await?);
        }
        let mut sold = Self::by_sale(lines, parts, add_ons);
        sold.retain(|sale, _| sales.contains(sale));
        Ok(sold)
    }

    pub async fn of_sale(sale: Uuid) -> laravel::Result<Vec<Self>> {
        let mut sold = Self::of_sales([sale]).await?;
        Ok(sold.remove(&sale).unwrap_or_default())
    }

    /// What every sale of `lines` and `add_ons` sold, by sale. `lines` has also those that the add-ons
    /// of another sale were taken with.
    pub fn by_sale(
        mut lines: Vec<SaleLine>,
        parts: Vec<SaleLinePart>,
        add_ons: Vec<SaleAddOn>,
    ) -> HashMap<Uuid, Vec<Self>> {
        lines.sort_by_key(|l| l.line_no);
        let mut parts = SaleLinePart::by_line(parts);
        let mut add_ons = SaleAddOn::by_line(add_ons);
        let mut sold: HashMap<Uuid, Vec<Self>> = HashMap::new();
        for line in lines {
            let parts = parts.remove(&line.id).unwrap_or_default();
            let taken = add_ons.remove(&line.id).unwrap_or_default();
            let taken: Vec<_> = taken
                .into_iter()
                .map(|add_on| (add_on.sale_id, Self::add_on(&line, add_on)))
                .collect();
            let items = sold.entry(line.sale_id).or_default();
            items.extend(Self::of_line(line, parts));
            for (sale, item) in taken {
                sold.entry(sale).or_default().push(item);
            }
        }
        sold
    }

    /// What `line` sold: the `parts` of a package in their order, or the item itself.
    pub fn of_line(line: SaleLine, parts: Vec<SaleLinePart>) -> Vec<Self> {
        if line.item_kind != ItemKind::Package {
            return vec![Self::alone(line)];
        }
        let own: Vec<i64> = parts
            .iter()
            .map(|p| p.unit_price_minor * p.quantity)
            .collect();
        let amounts = shares(line.line_total_minor, &own);
        let parts = parts.into_iter().zip(amounts);
        parts
            .map(|(part, amount)| Self::in_package(&line, part, amount))
            .collect()
    }

    /// The name of each wash, or dry, in `items`: run n is the nth.
    pub fn runs(items: &[Self], kind: MachineKind) -> Vec<String> {
        let of_kind = items.iter().filter(|i| i.kind.machine() == Some(kind));
        of_kind
            .flat_map(|i| (0..i.quantity).map(|_| i.name.clone()))
            .collect()
    }

    /// Whether something of `items` is to be done: a wash, a dry or a tracked service. Only such a
    /// sale makes an order (021 research R13).
    pub fn any_to_do(items: &[Self]) -> bool {
        items
            .iter()
            .any(|i| i.kind.machine().is_some() || i.tracked)
    }

    /// Whether one of `items` is a tracked service.
    pub fn any_tracked(items: &[Self]) -> bool {
        items.iter().any(|i| i.tracked)
    }

    /// Each item of `bought` with what was taken with it, by single item. What was taken with a package
    /// itself comes with the first item in it.
    pub fn with_add_ons(bought: &[Self]) -> Vec<(&Self, Vec<&Self>)> {
        let mut taken: HashMap<Uuid, Vec<&Self>> = HashMap::new();
        for item in bought.iter().filter(|i| i.taken_with.is_some()) {
            taken.entry(item.line_id).or_default().push(item);
        }
        let piece = |add_on: &&Self| add_on.taken_with.as_ref().map(|with| with.piece);
        taken.values_mut().for_each(|of| of.sort_by_key(piece));
        let items = bought.iter().filter(|i| i.taken_with.is_none());
        items
            .map(|item| (item, taken.remove(&item.line_id).unwrap_or_default()))
            .collect()
    }

    /// What of `bought` was taken with this item. What was taken with its package is not.
    fn taken<'a>(&'a self, bought: &'a [Self]) -> impl Iterator<Item = &'a Self> {
        let add_ons = bought.iter().filter(|i| i.taken_with.is_some());
        add_ons.filter(|i| self.part_id.is_none() && i.line_id == self.line_id)
    }

    /// Whether single item number `piece` asks for photos: as the strictest of this item and what was
    /// taken with that one.
    pub fn photo_asked(&self, bought: &[Self], piece: i64) -> Asks {
        let with_it = |i: &&Self| {
            i.taken_with
                .as_ref()
                .is_some_and(|with| with.piece == piece)
        };
        let add_ons = self.taken(bought).filter(with_it).map(|i| i.asks_photo);
        Asks::strictest(add_ons.chain([self.asks_photo]))
    }

    /// Whether the queue follows it as a service, for itself or for what was taken with it.
    pub fn is_followed(&self, bought: &[Self]) -> bool {
        self.tracked || self.taken(bought).any(|i| i.tracked)
    }

    /// The item itself and the package it was in.
    pub fn item_ids(&self) -> impl Iterator<Item = Uuid> {
        let package = self.package.as_ref().map(|p| p.item_id);
        [self.item_id].into_iter().chain(package)
    }

    /// The line itself, a package too.
    pub(super) fn alone(line: SaleLine) -> Self {
        Self {
            sale_id: line.sale_id,
            item_id: line.item_id,
            name: line.item_name,
            variant: SoldVariant::read(line.variant.as_deref()),
            kind: line.item_kind,
            quantity: line.quantity,
            amount_minor: line.line_total_minor,
            package: None,
            taken_with: None,
            line_id: line.id,
            line_no: line.line_no,
            part_id: None,
            part_no: None,
            tracked: line.tracked,
            queue_id: followed_in(line.shop_id, line.tracked, line.queue_id),
            asks_photo: line.asks_photo,
            no_photo: line.no_photo,
        }
    }

    fn in_package(line: &SaleLine, part: SaleLinePart, amount_minor: i64) -> Self {
        Self {
            sale_id: line.sale_id,
            item_id: part.item_id,
            name: part.item_name,
            variant: SoldVariant::read(part.variant.as_deref()),
            kind: part.item_kind,
            quantity: line.quantity * part.quantity,
            amount_minor,
            package: Some(SoldPackage {
                item_id: line.item_id,
                name: line.item_name.clone(),
                quantity: line.quantity,
            }),
            taken_with: None,
            line_id: line.id,
            line_no: line.line_no,
            part_id: Some(part.id),
            part_no: Some(part.part_no),
            tracked: part.tracked,
            queue_id: followed_in(part.shop_id, part.tracked, part.queue_id),
            asks_photo: part.asks_photo,
            no_photo: part.no_photo,
        }
    }

    fn add_on(line: &SaleLine, add_on: SaleAddOn) -> Self {
        Self {
            sale_id: add_on.sale_id,
            amount_minor: add_on.total_minor(),
            item_id: add_on.item_id,
            name: add_on.item_name,
            variant: SoldVariant::read(add_on.variant.as_deref()),
            kind: add_on.item_kind,
            quantity: add_on.quantity,
            package: None,
            taken_with: Some(TakenWith {
                add_on_id: add_on.id,
                item_id: line.item_id,
                name: line.item_name.clone(),
                piece: add_on.piece,
                pieces: line.quantity,
            }),
            line_id: line.id,
            line_no: line.line_no,
            part_id: None,
            part_no: None,
            tracked: add_on.tracked,
            queue_id: followed_in(add_on.shop_id, add_on.tracked, add_on.queue_id),
            asks_photo: add_on.asks_photo,
            no_photo: add_on.no_photo,
        }
    }
}
