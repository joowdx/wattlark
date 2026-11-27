//! Adding a shop (005 US1 AS1-3).

use askama::Template;
use axum::extract::Form;
use axum::response::Response;
use serde::Deserialize;
use serde_json::json;

use super::{Ctx, FormState, Layout, Opt, Shop, fail, re_render, render, see_other};

#[derive(Default)]
pub struct ShopValues {
    pub name: String,
    pub time_zone: String,
}

#[derive(Template)]
#[template(path = "shop_new.html")]
pub struct ShopNewPage {
    pub l: Layout,
    pub f: FormState<ShopValues>,
    pub zones: Vec<Opt>,
}

/// Every IANA zone, with a "choose" entry first.
pub fn zone_options(current: &str) -> Vec<Opt> {
    let mut out = vec![Opt::new("", "Choose a time zone", current)];
    let mut names: Vec<&str> = chrono_tz::TZ_VARIANTS.iter().map(|z| z.name()).collect();
    names.sort_unstable();
    out.extend(names.into_iter().map(|n| Opt::new(n, n, current)));
    out
}

async fn show(ctx: &Ctx, f: FormState<ShopValues>) -> Response {
    let l = match Layout::build(ctx, "Add a shop", None, "").await {
        Ok((l, _)) => l,
        Err(r) => return r,
    };
    let zones = zone_options(&f.values.time_zone);
    render(f.status, &ShopNewPage { l, f, zones })
}

pub async fn new_form(ctx: Ctx) -> Response {
    show(&ctx, FormState::default()).await
}

#[derive(Deserialize)]
pub struct ShopForm {
    #[serde(default)]
    name: String,
    #[serde(default)]
    time_zone: String,
}

pub async fn create(ctx: Ctx, Form(form): Form<ShopForm>) -> Response {
    let r = ctx
        .api
        .post::<Shop>(
            "/api/shops",
            json!({ "name": form.name, "time_zone": form.time_zone }),
        )
        .await;
    match r {
        Ok(s) => see_other(&format!("/shops/{}/status", s.id)),
        Err(e) if re_render(&e) => {
            let values = ShopValues {
                name: form.name,
                time_zone: form.time_zone,
            };
            show(&ctx, FormState::refused(values, &e)).await
        }
        Err(e) => fail(e),
    }
}
