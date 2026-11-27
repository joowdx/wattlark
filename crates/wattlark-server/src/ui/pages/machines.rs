//! Machines: the list and adding one (005 US1 AS1-4).

use askama::Template;
use axum::extract::{Form, Path};
use axum::response::Response;
use serde::Deserialize;
use serde_json::json;

use super::{Ctx, Device, FormState, Layout, Machine, Opt, fail, re_render, render, see_other};
use crate::ui::labels;

pub struct MachineRow {
    pub id: i64,
    pub name: String,
    pub kind: &'static str,
    pub active: bool,
    /// The assigned plug's MAC, or empty.
    pub plug: String,
}

#[derive(Default)]
pub struct MachineValues {
    pub name: String,
    pub kind: String,
}

#[derive(Template)]
#[template(path = "machines.html")]
pub struct MachinesPage {
    pub l: Layout,
    pub rows: Vec<MachineRow>,
    pub f: FormState<MachineValues>,
    pub kinds: Vec<Opt>,
}

pub fn kind_options(current: &str) -> Vec<Opt> {
    ["washer", "dryer"]
        .into_iter()
        .map(|k| Opt::new(k, labels::machine_kind(k), current))
        .collect()
}

async fn show(ctx: &Ctx, shop: i64, f: FormState<MachineValues>) -> Response {
    let (l, _) = match Layout::build(ctx, "Machines", Some(shop), "machines").await {
        Ok(v) => v,
        Err(r) => return r,
    };
    let machines: Vec<Machine> = match ctx.api.get(&format!("/api/shops/{shop}/machines")).await {
        Ok(m) => m,
        Err(e) => return fail(e),
    };
    let devices: Vec<Device> = match ctx.api.get(&format!("/api/shops/{shop}/devices")).await {
        Ok(d) => d,
        Err(e) => return fail(e),
    };
    let rows = machines
        .into_iter()
        .map(|m| MachineRow {
            plug: m
                .device_id
                .and_then(|d| devices.iter().find(|x| x.id == d))
                .map(|d| d.mac.clone())
                .unwrap_or_default(),
            id: m.id,
            name: m.name,
            kind: labels::machine_kind(&m.kind),
            active: m.active,
        })
        .collect();
    let kinds = kind_options(&f.values.kind);
    render(f.status, &MachinesPage { l, rows, f, kinds })
}

pub async fn page(ctx: Ctx, Path(shop): Path<i64>) -> Response {
    show(&ctx, shop, FormState::default()).await
}

#[derive(Deserialize)]
pub struct MachineForm {
    #[serde(default)]
    name: String,
    #[serde(default)]
    kind: String,
}

pub async fn create(ctx: Ctx, Path(shop): Path<i64>, Form(form): Form<MachineForm>) -> Response {
    let r = ctx
        .api
        .post::<Machine>(
            &format!("/api/shops/{shop}/machines"),
            json!({ "name": form.name, "kind": form.kind }),
        )
        .await;
    match r {
        Ok(_) => see_other(&format!("/shops/{shop}/machines")),
        Err(e) if re_render(&e) => {
            let values = MachineValues {
                name: form.name,
                kind: form.kind,
            };
            show(&ctx, shop, FormState::refused(values, &e)).await
        }
        Err(e) => fail(e),
    }
}
