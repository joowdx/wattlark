//! Machines: the list, adding one (005 US1 AS1-4), renaming and retiring one, and putting a
//! plug on it (US3 AS3-1..3, research R11).

use std::collections::BTreeMap;

use askama::Template;
use axum::extract::{Form, Path};
use axum::http::StatusCode;
use axum::response::Response;
use serde::Deserialize;
use serde_json::{Value, json};

use super::{
    Ctx, Device, FormState, Layout, Machine, Opt, alert_text, fail, form_id, not_found, re_render,
    render, see_other,
};
use crate::ui::client::ApiErr;
use crate::ui::labels;

/// One plug in a machine's plug picker, with the machine that holds it (R11).
pub struct PlugOpt {
    pub value: String,
    pub label: String,
    pub mac: String,
    pub selected: bool,
    /// The holding machine's name and id; empty and 0 when the plug is on no machine.
    pub holder: String,
    pub holder_id: i64,
}

/// data-model.md `MachineRow`.
pub struct MachineRow {
    pub id: i64,
    pub name: String,
    pub kind: &'static str,
    pub active: bool,
    /// The assigned plug's MAC, or empty.
    pub plug: String,
    /// Prefix for the ids of this row's form fields.
    pub form: String,
    /// The name field's value: the saved name, or what was refused.
    pub edit_name: String,
    pub name_err: String,
    pub active_opts: Vec<Opt>,
    pub plugs: Vec<PlugOpt>,
    /// A refusal of a change to this machine.
    pub alert: String,
}

#[derive(Default)]
pub struct MachineValues {
    pub name: String,
    pub kind: String,
}

/// A refused change to one machine, shown in its row.
pub struct Edit {
    pub id: i64,
    pub name: Option<String>,
    pub fields: BTreeMap<String, String>,
    pub alert: String,
    pub status: StatusCode,
}

impl Edit {
    fn refused(id: i64, name: Option<String>, e: &ApiErr, alert: String) -> Self {
        Self {
            id,
            name,
            fields: e.fields.clone(),
            alert,
            status: e.status,
        }
    }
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

fn plug_label(d: &Device, holder: Option<&Machine>) -> String {
    let mut s = d.mac.clone();
    match holder {
        Some(m) => s.push_str(&format!(" — on {}", m.name)),
        None => s.push_str(" — on no machine"),
    }
    if !d.enabled {
        s.push_str(" (disabled)");
    }
    s
}

async fn show(ctx: &Ctx, shop: i64, f: FormState<MachineValues>, edit: Option<Edit>) -> Response {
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
    let holder = |d: &Device| machines.iter().find(|m| m.device_id == Some(d.id));
    let rows = machines
        .iter()
        .map(|m| {
            let mine = edit.as_ref().filter(|e| e.id == m.id);
            MachineRow {
                plug: m
                    .device_id
                    .and_then(|d| devices.iter().find(|x| x.id == d))
                    .map(|d| d.mac.clone())
                    .unwrap_or_default(),
                form: format!("machine-{}", m.id),
                edit_name: mine
                    .and_then(|e| e.name.clone())
                    .unwrap_or_else(|| m.name.clone()),
                name_err: mine
                    .and_then(|e| e.fields.get("name").cloned())
                    .unwrap_or_default(),
                active_opts: vec![
                    Opt::new("1", "Yes", if m.active { "1" } else { "0" }),
                    Opt::new("0", "No", if m.active { "1" } else { "0" }),
                ],
                plugs: devices
                    .iter()
                    .map(|d| {
                        let h = holder(d);
                        PlugOpt {
                            value: d.id.to_string(),
                            label: plug_label(d, h),
                            mac: d.mac.clone(),
                            selected: m.device_id == Some(d.id),
                            holder: h.map(|h| h.name.clone()).unwrap_or_default(),
                            holder_id: h.map_or(0, |h| h.id),
                        }
                    })
                    .collect(),
                alert: mine.map(|e| e.alert.clone()).unwrap_or_default(),
                id: m.id,
                name: m.name.clone(),
                kind: labels::machine_kind(&m.kind),
                active: m.active,
            }
        })
        .collect();
    let kinds = kind_options(&f.values.kind);
    let status = edit.as_ref().map_or(f.status, |e| e.status);
    render(status, &MachinesPage { l, rows, f, kinds })
}

pub async fn page(ctx: Ctx, Path(shop): Path<i64>) -> Response {
    show(&ctx, shop, FormState::default(), None).await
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
            show(&ctx, shop, FormState::refused(values, &e), None).await
        }
        Err(e) => fail(e),
    }
}

#[derive(Deserialize)]
pub struct EditForm {
    /// The shop whose page to show again; the API decides what the machine belongs to.
    #[serde(default)]
    shop: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    active: String,
}

/// `POST /machines/{id}`: rename, mark in use or not.
pub async fn update(ctx: Ctx, Path(id): Path<i64>, Form(form): Form<EditForm>) -> Response {
    let Ok(Some(shop)) = form_id("shop", &form.shop) else {
        return not_found();
    };
    let r = ctx
        .api
        .patch::<Machine>(
            &format!("/api/machines/{id}"),
            json!({ "name": form.name, "active": form.active != "0" }),
        )
        .await;
    match r {
        Ok(_) => see_other(&format!("/shops/{shop}/machines")),
        Err(e) if re_render(&e) => {
            let edit = Edit::refused(id, Some(form.name), &e, alert_text(&e));
            show(&ctx, shop, FormState::default(), Some(edit)).await
        }
        Err(e) => fail(e),
    }
}

#[derive(Deserialize)]
pub struct PlugForm {
    #[serde(default)]
    shop: String,
    /// Empty: take the plug off the machine.
    #[serde(default)]
    device_id: String,
    /// "1" once the owner confirmed moving a plug from the machine holding it (R11).
    #[serde(default, rename = "move")]
    move_: String,
}

async fn put_device(ctx: &Ctx, machine: i64, device: Option<i64>) -> Result<Machine, ApiErr> {
    ctx.api
        .put::<Machine>(
            &format!("/api/machines/{machine}/device"),
            json!({ "device_id": device.map_or(Value::Null, Value::from) }),
        )
        .await
}

/// `POST /machines/{id}/plug`: put a plug on the machine, take it off, or (with `move=1`) move
/// it from the machine holding it — two audited API calls, undone if the second fails.
pub async fn set_plug(ctx: Ctx, Path(id): Path<i64>, Form(form): Form<PlugForm>) -> Response {
    let Ok(Some(shop)) = form_id("shop", &form.shop) else {
        return not_found();
    };
    let device = match form_id("device_id", &form.device_id) {
        Ok(d) => d,
        Err(e) => {
            let edit = Edit::refused(id, None, &e, alert_text(&e));
            return show(&ctx, shop, FormState::default(), Some(edit)).await;
        }
    };
    let machines: Vec<Machine> = match ctx.api.get(&format!("/api/shops/{shop}/machines")).await {
        Ok(m) => m,
        Err(e) => return fail(e),
    };
    let holder = device.and_then(|d| {
        machines
            .iter()
            .find(|m| m.device_id == Some(d) && m.id != id)
    });

    let mut undo = None;
    if form.move_ == "1"
        && let (Some(h), Some(d)) = (holder, device)
    {
        if let Err(e) = put_device(&ctx, h.id, None).await {
            return refused(&ctx, shop, id, &e, alert_text(&e)).await;
        }
        undo = Some((h, d));
    }
    match put_device(&ctx, id, device).await {
        Ok(_) => see_other(&format!("/shops/{shop}/machines")),
        Err(e) => {
            let mut alert = match holder {
                Some(h) if e.code == "device_assigned_elsewhere" => format!(
                    "This plug is on {}. Take it off there first, or choose it again and \
                     confirm the move.",
                    h.name
                ),
                _ => alert_text(&e),
            };
            if let Some((h, d)) = undo
                && let Err(back) = put_device(&ctx, h.id, Some(d)).await
            {
                tracing::error!(machine = h.id, device = d, error = %back.message, "plug move rollback failed");
                alert.push_str(&format!(
                    " Putting the plug back on {} failed too: it is now on no machine.",
                    h.name
                ));
            }
            refused(&ctx, shop, id, &e, alert).await
        }
    }
}

async fn refused(ctx: &Ctx, shop: i64, id: i64, e: &ApiErr, alert: String) -> Response {
    if re_render(e) {
        let edit = Edit::refused(id, None, e, alert);
        show(ctx, shop, FormState::default(), Some(edit)).await
    } else {
        fail(e.clone())
    }
}
