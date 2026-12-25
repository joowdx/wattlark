//! The seven pages of Setup, for the tests of what they share.

use app::models::{PaymentMethodVersion, Phone, Shop, User};
use laravel::str::Uuid;
use serde_json::{Value, json};

use super::{Api, Fixture, Tab, price_list, records, seed};

/// Each page's name on its tab, in their order, and its address.
pub fn setup_pages(shop: Uuid) -> [(&'static str, String); 7] {
    [
        ("Machines", "machines"),
        ("Plugs", "plugs"),
        ("Prices", "items"),
        ("Payments", "payment-methods"),
        ("Attendants", "attendants"),
        ("Devices", "phones"),
        ("Shop", "settings"),
    ]
    .map(|(name, page)| (name, format!("/shops/{shop}/{page}")))
}

/// A shop with something in every list of Setup, more than a phone shows at once.
pub async fn a_full_shop(t: &Api) -> Fixture {
    let f = seed(t).await;
    let ana = records(&f).await.ana;
    let shop = Shop::find(f.shop).await.unwrap().expect("the shop");
    let owner = User::factory().create().await.unwrap();
    price_list(f.shop, ana.id, 12).await;
    for i in 2..=8 {
        t.create_machine(f.shop, &format!("Washer {i}")).await;
        User::factory()
            .attendant(shop.id)
            .state(move |u, _| u.username(format!("attendant{i}")))
            .create()
            .await
            .unwrap();
        Phone::factory()
            .recycle(&shop)
            .state(move |p, _| p.name(format!("Tablet {i}")))
            .create()
            .await
            .unwrap();
        PaymentMethodVersion::factory()
            .recycle(&shop)
            .recycle(&owner)
            .named(&format!("Bank {i}"))
            .create()
            .await
            .unwrap();
    }
    f
}

/// A shop with nothing in any list of Setup.
pub async fn an_empty_shop(t: &Api) -> Uuid {
    t.create_shop("New shop").await
}

pub async fn rename_shop(t: &Api, shop: Uuid, name: &str) {
    t.patch(&format!("/api/shops/{shop}"), json!({ "name": name }))
        .await
        .assert_ok();
}

/// Where each tab of Setup stands on the open page: its name, then left, top, width and height.
pub async fn where_the_tabs_stand(tab: &Tab) -> Value {
    tab.js(
        "[...document.querySelectorAll('nav[aria-label=Setup] a')].map(a => {
            const { x, y, width, height } = a.getBoundingClientRect();
            return [a.textContent, x, y + a.closest('main').scrollTop, width, height];
        })",
    )
    .await
}
