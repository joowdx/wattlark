//! Plug vendor accounts (005 US1 AS1-5, AS1-9). A row has no password field at all, so a
//! template cannot show one (data-model.md `AccountRow`).

use askama::Template;
use axum::extract::{Form, Path};
use axum::response::Response;
use serde::Deserialize;
use serde_json::json;

use super::{
    Account, Ctx, FormState, Layout, Opt, fail, local_time, re_render, render, safe_next, see_other,
};
use crate::ui::labels;

pub struct AccountRow {
    pub id: i64,
    pub login: String,
    pub vendor: &'static str,
    pub status: &'static str,
    pub needs_password: bool,
    pub password_set: String,
}

#[derive(Default)]
pub struct AccountValues {
    pub vendor: String,
    pub login: String,
}

#[derive(Template)]
#[template(path = "accounts.html")]
pub struct AccountsPage {
    pub l: Layout,
    pub rows: Vec<AccountRow>,
    pub f: FormState<AccountValues>,
    pub vendors: Vec<Opt>,
    pub back: String,
}

impl AccountRow {
    pub fn from(a: Account, zone: &str) -> Self {
        Self {
            id: a.id,
            vendor: labels::vendor(&a.vendor),
            status: labels::account_status(&a.status),
            needs_password: a.status == "needs_password",
            password_set: local_time(a.password_set_ms, zone),
            login: a.login,
        }
    }
}

fn vendor_options(ctx: &Ctx, current: &str) -> Vec<Opt> {
    let mut vendors: Vec<&str> = ctx.ui.app.registry.drivers().map(|d| d.vendor).collect();
    vendors.sort_unstable();
    vendors.dedup();
    vendors
        .into_iter()
        .map(|v| Opt::new(v, labels::vendor(v), current))
        .collect()
}

async fn show(ctx: &Ctx, shop: i64, f: FormState<AccountValues>) -> Response {
    let (l, s) = match Layout::build(ctx, "Accounts", Some(shop), "accounts").await {
        Ok(v) => v,
        Err(r) => return r,
    };
    let zone = s.map(|s| s.time_zone).unwrap_or_default();
    let accounts: Vec<Account> = match ctx.api.get(&format!("/api/shops/{shop}/accounts")).await {
        Ok(a) => a,
        Err(e) => return fail(e),
    };
    let rows = accounts
        .into_iter()
        .map(|a| AccountRow::from(a, &zone))
        .collect();
    let vendors = vendor_options(ctx, &f.values.vendor);
    render(
        f.status,
        &AccountsPage {
            l,
            rows,
            f,
            vendors,
            back: format!("/shops/{shop}/accounts"),
        },
    )
}

pub async fn page(ctx: Ctx, Path(shop): Path<i64>) -> Response {
    show(&ctx, shop, FormState::default()).await
}

#[derive(Deserialize)]
pub struct AccountForm {
    #[serde(default)]
    vendor: String,
    #[serde(default)]
    login: String,
    #[serde(default)]
    password: String,
}

pub async fn create(ctx: Ctx, Path(shop): Path<i64>, Form(form): Form<AccountForm>) -> Response {
    let r = ctx
        .api
        .post::<Account>(
            &format!("/api/shops/{shop}/accounts"),
            json!({ "vendor": form.vendor, "login": form.login, "password": form.password }),
        )
        .await;
    match r {
        Ok(_) => see_other(&format!("/shops/{shop}/accounts")),
        Err(e) if re_render(&e) => {
            let values = AccountValues {
                vendor: form.vendor,
                login: form.login,
            };
            show(&ctx, shop, FormState::refused(values, &e)).await
        }
        Err(e) => fail(e),
    }
}

#[derive(Deserialize)]
pub struct PasswordForm {
    #[serde(default)]
    password: String,
    #[serde(default)]
    back: String,
}

/// Re-enter an account's password; returns to `back` (a local path) or the accounts list.
pub async fn set_password(
    ctx: Ctx,
    Path(id): Path<i64>,
    Form(form): Form<PasswordForm>,
) -> Response {
    let r = ctx
        .api
        .put::<Account>(
            &format!("/api/accounts/{id}/password"),
            json!({ "password": form.password }),
        )
        .await;
    match r {
        Ok(a) => {
            let back = safe_next(&form.back);
            if back == "/" {
                see_other(&format!("/shops/{}/accounts", a.shop_id))
            } else {
                see_other(back)
            }
        }
        Err(e) => fail(e),
    }
}
