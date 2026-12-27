//! Spec 021: what an item asks for when it is sold, and what a sale still lacks of it, over the
//! examples that the app's tests read too.

use app::actions::sale_asks::{Lack, Sold, lacking};
use app::actions::sale_photos::{NewPhoto, Taken};
use app::actions::single_items::{AskingAddOn, SingleItems};
use app::models::{AskedFor, Asks, CatalogueItem, ItemKind, NoPhoto};
use laravel::model::update;
use laravel::testing::prelude::*;
use serde::Deserialize;
use serde_json::{Value, json};

fn start(kind: ItemKind) -> (Asks, Asks, bool) {
    let asked = AskedFor::start(kind);
    (asked.photo, asked.name, asked.tracked)
}

#[test]
fn f021_as1_1_a_new_service_asks_for_nothing_and_is_not_tracked() {
    for kind in [ItemKind::Service, ItemKind::Product, ItemKind::Package] {
        assert_eq!(start(kind), (Asks::No, Asks::No, false), "{kind:?}");
    }
}

#[test]
fn f021_as1_2_a_new_wash_or_dry_has_an_optional_name_and_no_photo() {
    for kind in [ItemKind::Washer, ItemKind::Dryer] {
        assert_eq!(start(kind), (Asks::No, Asks::Optional, false), "{kind:?}");
    }
}

#[test]
fn f021_as3_4_the_strictest_choice_of_many_is_the_one_that_counts() {
    use Asks::{No, Optional, Required};
    assert_eq!(Asks::strictest([]), No);
    assert_eq!(Asks::strictest([No, No]), No);
    assert_eq!(Asks::strictest([Optional, No]), Optional);
    assert_eq!(Asks::strictest([Optional, Required, No]), Required);
}

#[laravel::test]
async fn f021_as1_4_an_item_keeps_what_it_asks_for(_app: Application) {
    let item = CatalogueItem::factory().service().create().await.unwrap();
    let kept = async || {
        let item = CatalogueItem::find_or_fail(item.id).await.unwrap();
        (item.asks_photo, item.asks_name, item.tracked)
    };
    assert_eq!(kept().await, (Asks::No, Asks::No, false));
    update!(CatalogueItem::query().filter(CatalogueItem::id.eq(item.id)) {
        asks_photo: Asks::Required,
        asks_name: Asks::Optional,
        tracked: true,
    })
    .await
    .unwrap();
    assert_eq!(kept().await, (Asks::Required, Asks::Optional, true));
}

#[derive(Deserialize)]
struct Examples {
    sales: Vec<Example>,
}

#[derive(Deserialize)]
struct Example {
    what: String,
    sold: Vec<ExampleItem>,
    name: Option<String>,
    asks_name: Asks,
    /// The place of each item without a photo it needs, with the number of the first single one, then
    /// `name`.
    lacks: Vec<Value>,
}

#[derive(Deserialize)]
struct ExampleItem {
    asks_photo: Asks,
    asks_name: Asks,
    /// How many each single one has.
    photos: Vec<usize>,
    no_photo: Option<NoPhoto>,
    /// What was taken with it (024).
    #[serde(default)]
    add_ons: Vec<ExampleAddOn>,
}

#[derive(Deserialize)]
struct ExampleAddOn {
    piece: i64,
    asks_photo: Asks,
    asks_name: Asks,
    no_photo: Option<NoPhoto>,
}

fn asked(photo: Asks, name: Asks) -> AskedFor {
    AskedFor {
        photo,
        name,
        tracked: false,
        queue: None,
    }
}

impl ExampleItem {
    fn single_items(&self) -> SingleItems {
        let add_ons = self.add_ons.iter().map(|add_on| AskingAddOn {
            piece: add_on.piece,
            asked: asked(add_on.asks_photo, add_on.asks_name),
            no_photo: add_on.no_photo,
        });
        SingleItems {
            asked: asked(self.asks_photo, self.asks_name),
            pieces: self.photos.len() as i64,
            add_ons: add_ons.collect(),
        }
    }

    fn taken(&self) -> Taken {
        let of_each = (1..).zip(&self.photos);
        let pieces = of_each.flat_map(|(piece, photos)| vec![piece; *photos]);
        let photo = |piece| NewPhoto {
            piece,
            sha256: String::new(),
            before_ms: 0,
        };
        Taken {
            photos: pieces.map(photo).collect(),
            no_photo: self.no_photo,
        }
    }
}

#[test]
fn f021_fr011_the_examples_that_the_app_reads_too() {
    let examples: Examples = serde_json::from_str(include_str!("fixtures/sale_asks.json")).unwrap();
    for example in examples.sales {
        let taken: Vec<Taken> = example.sold.iter().map(ExampleItem::taken).collect();
        let sold = example.sold.iter().zip(&taken);
        let sold: Vec<Sold> = sold
            .map(|(item, taken)| Sold::new(&item.single_items(), taken))
            .collect();
        let strictest = Asks::strictest(sold.iter().map(|s| s.name));
        assert_eq!(strictest, example.asks_name, "{}", example.what);

        let lacks = lacking(&sold, example.name.as_deref()).into_iter();
        let lacks: Vec<Value> = lacks
            .map(|lack| match lack {
                Lack::Photo { at, piece } => json!([at, piece]),
                Lack::Name => "name".into(),
            })
            .collect();
        assert_eq!(lacks, example.lacks, "{}", example.what);
    }
}
