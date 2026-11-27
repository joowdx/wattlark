//! Adding a shop (005 US1 AS1-3) and its settings (US3 AS3-6).

use askama::Template;
use axum::extract::{Form, Path};
use axum::response::Response;
use serde::Deserialize;
use serde_json::json;

use super::{Ctx, FormState, Layout, Opt, Shop, fail, re_render, render, see_other};
use crate::ui::client::ApiErr;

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

#[derive(Default)]
pub struct SettingsValues {
    pub name: String,
    pub time_zone: String,
    pub gap_threshold_s: String,
}

#[derive(Template)]
#[template(path = "shop_settings.html")]
pub struct SettingsPage {
    pub l: Layout,
    pub f: FormState<SettingsValues>,
    pub zones: Vec<Opt>,
}

async fn show_settings(ctx: &Ctx, shop: i64, f: Option<FormState<SettingsValues>>) -> Response {
    let (l, current) = match Layout::build(ctx, "Settings", Some(shop), "settings").await {
        Ok(v) => v,
        Err(r) => return r,
    };
    let f = f.unwrap_or_else(|| {
        let s = current.unwrap_or_else(|| unreachable!("Layout::build checked the shop"));
        FormState {
            values: SettingsValues {
                name: s.name,
                time_zone: s.time_zone,
                gap_threshold_s: s.gap_threshold_s.to_string(),
            },
            ..FormState::default()
        }
    });
    let zones = zone_options(&f.values.time_zone);
    render(f.status, &SettingsPage { l, f, zones })
}

/// `GET /shops/{id}/settings`.
pub async fn settings(ctx: Ctx, Path(shop): Path<i64>) -> Response {
    show_settings(&ctx, shop, None).await
}

#[derive(Deserialize)]
pub struct SettingsForm {
    #[serde(default)]
    name: String,
    #[serde(default)]
    time_zone: String,
    #[serde(default)]
    gap_threshold_s: String,
}

/// `POST /shops/{id}/settings`: name, time zone and gap threshold (AS3-6).
pub async fn save_settings(
    ctx: Ctx,
    Path(shop): Path<i64>,
    Form(form): Form<SettingsForm>,
) -> Response {
    let r = match form.gap_threshold_s.trim().parse::<i64>() {
        Ok(g) => {
            ctx.api
                .patch::<Shop>(
                    &format!("/api/shops/{shop}"),
                    json!({ "name": form.name, "time_zone": form.time_zone, "gap_threshold_s": g }),
                )
                .await
        }
        Err(_) => Err(ApiErr::field(
            "gap_threshold_s",
            "Enter a whole number of seconds, 5–300.",
        )),
    };
    match r {
        Ok(_) => see_other(&format!("/shops/{shop}/settings")),
        Err(e) if re_render(&e) => {
            let values = SettingsValues {
                name: form.name,
                time_zone: form.time_zone,
                gap_threshold_s: form.gap_threshold_s,
            };
            show_settings(&ctx, shop, Some(FormState::refused(values, &e))).await
        }
        Err(e) => fail(e),
    }
}
