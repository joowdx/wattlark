//! The ready-made pictures of services, products and packages (016 data-model.md "The set"): an icon of the
//! item's kind and one of 13 colours. A washer or dryer item has the machine's picture instead.
//! A key or a number never gets another meaning; new ones are added. The drawings and the shades
//! are in `resources/pictures/`.

use super::ItemKind;

/// An icon's key, and the name the owner reads.
pub type Icon = (&'static str, &'static str);

/// The first of each kind is its plain picture.
const SERVICES: [Icon; 13] = [
    ("stars", "Stars"),
    ("shoe", "Shoe"),
    ("polo", "Polo or shirt"),
    ("pants", "Pants"),
    ("dress", "Dress"),
    ("blanket", "Blanket or comforter"),
    ("curtain", "Curtain"),
    ("toy", "Stuffed toy"),
    ("bag", "Bag"),
    ("folded", "Folded clothes"),
    ("iron", "Iron"),
    ("hanger", "Hanger"),
    ("delivery", "Pickup and delivery"),
];

const PRODUCTS: [Icon; 13] = [
    ("sachet", "Sachet"),
    ("detergent", "Liquid detergent"),
    ("powder", "Powder detergent"),
    ("soap", "Soap bar"),
    ("pods", "Laundry pods"),
    ("conditioner", "Fabric conditioner"),
    ("bleach", "Bleach"),
    ("stain", "Stain remover"),
    ("sheets", "Dryer sheets"),
    ("laundry-bag", "Laundry bag"),
    ("brush", "Brush"),
    ("drink", "Cold drink"),
    ("snack", "Snack"),
];

/// Of every package; not for the owner to choose (018 research R12).
const PACKAGES: [Icon; 1] = [("package", "Package")];

/// By the number an item keeps.
const COLOURS: [&str; 13] = [
    "Violet", "Pink", "Indigo", "Amber", "Lime", "Red", "Magenta", "Sky", "Tan", "Green", "Grey",
    "Yellow", "Teal",
];

/// The colour of a service nobody chose one for; never suggested for a product.
pub const TEAL: i64 = 12;

/// The icons an item of `kind` can have; none for a washer or dryer item.
pub fn icons(kind: ItemKind) -> &'static [Icon] {
    match kind {
        ItemKind::Service => &SERVICES,
        ItemKind::Product => &PRODUCTS,
        ItemKind::Package => &PACKAGES,
        ItemKind::Washer | ItemKind::Dryer => &[],
    }
}

/// The icon of an item of `kind` nobody chose one for.
pub fn plain_icon(kind: ItemKind) -> Option<&'static str> {
    icons(kind).first().map(|(key, _)| *key)
}

pub fn icon_name(key: &str) -> Option<&'static str> {
    let mut all = SERVICES.iter().chain(&PRODUCTS).chain(&PACKAGES);
    all.find(|(known, _)| *known == key).map(|(_, name)| *name)
}

/// Every colour and its name in the order shown: a service's own first.
pub fn colours() -> impl Iterator<Item = (i64, &'static str)> {
    let numbered = || (0..).zip(COLOURS);
    let teal = numbered().filter(|(colour, _)| *colour == TEAL);
    teal.chain(numbered().filter(|(colour, _)| *colour != TEAL))
}

pub fn colour_name(colour: i64) -> Option<&'static str> {
    COLOURS.get(usize::try_from(colour).ok()?).copied()
}
