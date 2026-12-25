//! Spec 021: what an item asks for when it is sold, and what a sale still lacks of it, over the
//! examples that the app's tests read too.

use app::actions::sale_asks::{Lack, Sold, lacking};
use app::models::{AskedFor, Asks, CatalogueItem, ItemKind, NoPhoto};
use laravel::model::update;
use laravel::testing::prelude::*;
use serde::Deserialize;
use serde_json::Value;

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
    /// The place of each item without its photo, then `name`.
    lacks: Vec<Value>,
}

#[derive(Deserialize)]
struct ExampleItem {
    asks_photo: Asks,
    asks_name: Asks,
    photos: usize,
    no_photo: Option<NoPhoto>,
}

impl ExampleItem {
    fn sold(&self) -> Sold {
        Sold {
            asked: AskedFor {
                photo: self.asks_photo,
                name: self.asks_name,
                tracked: false,
            },
            photos: self.photos,
            no_photo: self.no_photo,
        }
    }
}

#[test]
fn f021_fr011_the_examples_that_the_app_reads_too() {
    let examples: Examples = serde_json::from_str(include_str!("fixtures/sale_asks.json")).unwrap();
    for example in examples.sales {
        let sold: Vec<Sold> = example.sold.iter().map(ExampleItem::sold).collect();
        let strictest = Asks::strictest(sold.iter().map(|s| s.asked.name));
        assert_eq!(strictest, example.asks_name, "{}", example.what);

        let lacks = lacking(&sold, example.name.as_deref()).into_iter();
        let lacks: Vec<Value> = lacks
            .map(|lack| match lack {
                Lack::Photo { at } => at.into(),
                Lack::Name => "name".into(),
            })
            .collect();
        assert_eq!(lacks, example.lacks, "{}", example.what);
    }
}
