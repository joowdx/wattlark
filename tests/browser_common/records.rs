//! What a working shop has on record, for the tests of the pages that show it.

use app::actions::{Made, void_requests};
use app::models::{CatalogueItem, Phone, Sale, Shift, Shop, User, VoidRequest};

use super::Fixture;

pub struct Records {
    pub shift: Shift,
    pub waiting: VoidRequest,
    pub ana: User,
    pub product: CatalogueItem,
}

/// An attendant's open shift with two sales, one of them asked to be voided, and a product.
pub async fn records(f: &Fixture) -> Records {
    let shop = Shop::find(f.shop).await.unwrap().expect("the shop");
    let ana = User::factory()
        .attendant(shop.id)
        .state(|u, _| u.username("ana"))
        .create()
        .await
        .unwrap();
    let shift = Shift::factory()
        .recycle(&shop)
        .recycle(&ana)
        .create()
        .await
        .unwrap();
    let sale = || {
        Sale::factory()
            .recycle(&shop)
            .recycle(&shift)
            .recycle(&ana)
            .create()
    };
    let asked = sale().await.unwrap();
    sale().await.unwrap();
    let made = Made::at(app::support::now_ms());
    let waiting = void_requests::request(&ana, &asked, "Wrong item", None, &made)
        .await
        .unwrap();
    let product = CatalogueItem::factory()
        .recycle(&shop)
        .product("sachet")
        .state(|i, _| i.name("Soap"))
        .priced(1_500, ana.id)
        .create()
        .await
        .unwrap();
    Phone::factory()
        .recycle(&shop)
        .state(|p, _| p.name("Old phone".to_owned()))
        .create()
        .await
        .unwrap();
    Records {
        shift,
        waiting,
        ana,
        product,
    }
}
