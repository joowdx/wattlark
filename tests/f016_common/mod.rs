//! What the 016 tests share: adding and changing items through the owner's forms, and reading them.
#![allow(dead_code)]

use app::models::{CatalogueItem, Shop, User};
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::Value;

pub struct Fx {
    pub owner: User,
    pub shop: Shop,
}

pub async fn fx() -> Fx {
    Fx {
        owner: User::factory().create().await.unwrap(),
        shop: Shop::factory().create().await.unwrap(),
    }
}

/// What the form sends for an item of `kind`, with nothing said about its picture.
pub fn form(name: &str, kind: &str) -> Vec<(String, String)> {
    let mut form = vec![("name", name), ("kind", kind), ("price", "15.00")];
    if kind == "product" {
        form.push(("unit", "sachet"));
    }
    form.into_iter()
        .map(|(k, v)| (k.to_owned(), v.to_owned()))
        .collect()
}

pub fn with(mut form: Vec<(String, String)>, picture: &[(&str, &str)]) -> Vec<(String, String)> {
    form.extend(picture.iter().map(|(k, v)| (k.to_string(), v.to_string())));
    form
}

impl Fx {
    pub fn list(&self) -> String {
        format!("/shops/{}/prices", self.shop.id)
    }

    /// The Price list after the form was sent.
    pub async fn add(&self, app: &Application, form: Vec<(String, String)>) -> TestResponse {
        let list = self.list();
        app.post(&list)
            .acting_as(&self.owner)
            .from(&list)
            .form(form)
            .follow_redirects()
            .await
    }

    pub async fn change(
        &self,
        app: &Application,
        item: laravel::str::Uuid,
        form: &[(&str, &str)],
    ) -> TestResponse {
        app.patch(format!("/items/{item}"))
            .acting_as(&self.owner)
            .from(&self.list())
            .form(form.to_vec())
            .follow_redirects()
            .await
    }

    pub async fn page(&self, app: &Application, path: &str) -> laravel::inertia::AssertablePage {
        app.get(path)
            .acting_as(&self.owner)
            .await
            .assert_ok()
            .assert_inertia()
    }

    /// The item's row on the Price list.
    pub async fn row(&self, app: &Application, name: &str) -> Value {
        let page = self.page(app, &self.list()).await;
        let rows = page.prop("items").unwrap().as_array().unwrap();
        let row = rows.iter().find(|r| r["name"] == name);
        row.unwrap_or_else(|| panic!("no {name}")).clone()
    }

    pub async fn item(&self, name: &str) -> CatalogueItem {
        CatalogueItem::query()
            .filter(CatalogueItem::shop_id.eq(self.shop.id))
            .filter(CatalogueItem::name.eq(name.to_owned()))
            .first()
            .await
            .unwrap()
            .unwrap()
    }

    /// What the newest entries of the change history say, newest first.
    pub async fn history(&self, app: &Application) -> Vec<String> {
        let page = self.page(app, "/system").await;
        let rows = page.prop("history").unwrap().as_array().unwrap();
        rows.iter()
            .map(|r| r["what"].as_str().unwrap().to_owned())
            .collect()
    }
}
