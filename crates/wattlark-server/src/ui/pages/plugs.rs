//! Plugs: the registered list, scanning the network or one IP, and registering a plug
//! (005 US1 AS1-6 … AS1-9).

use askama::Template;
use axum::extract::{Form, Path};
use axum::http::StatusCode;
use axum::response::Response;
use serde::Deserialize;
use serde_json::{Value, json};

use super::{
    Account, Ctx, Device, FormState, Layout, Machine, Opt, fail, form_id, re_render, render,
    see_other,
};
use crate::ui::client::ApiErr;

pub struct PlugRow {
    pub id: i64,
    pub mac: String,
    pub model: String,
    pub ip: String,
    pub machine: String,
    pub enabled: bool,
    /// The question asked before disabling it (AS3-4).
    pub disable_ask: String,
}

/// One plug a scan found (data-model.md `FoundRow`).
pub struct FoundRow {
    pub mac: String,
    pub ip: String,
    pub model: String,
    /// Registered: the machine it is on, or empty.
    pub registered: bool,
    pub machine: String,
    /// Not registered and a driver handles it: the register form's hidden driver.
    pub driver: String,
}

#[derive(Deserialize)]
struct FoundOut {
    mac: String,
    ip: String,
    model: String,
    driver: Option<String>,
    registered_device_id: Option<i64>,
}

#[derive(Default)]
pub struct ScanValues {
    pub account_id: String,
    pub target: String,
}

#[derive(Default)]
pub struct RegisterValues {
    pub mac: String,
    pub ip: String,
    pub driver: String,
    pub account_id: String,
    pub machine_id: String,
}

#[derive(Template)]
#[template(path = "plugs.html")]
pub struct PlugsPage {
    pub l: Layout,
    pub rows: Vec<PlugRow>,
    pub has_accounts: bool,
    pub scan: FormState<ScanValues>,
    pub scan_accounts: Vec<Opt>,
    pub reg: FormState<RegisterValues>,
    pub reg_accounts: Vec<Opt>,
    pub reg_drivers: Vec<Opt>,
    pub reg_machines: Vec<Opt>,
    /// A scan ran: show the results section.
    pub scanned: bool,
    pub found: Vec<FoundRow>,
    pub found_account: i64,
    pub machine_choices: Vec<Opt>,
    /// The scan's account refused its password: the re-enter form for it, or 0.
    pub reenter: i64,
    pub reenter_login: String,
}

#[derive(Default)]
struct Extra {
    scan: FormState<ScanValues>,
    reg: FormState<RegisterValues>,
    scanned: bool,
    found: Vec<FoundOut>,
    reenter: i64,
}

async fn show(ctx: &Ctx, shop: i64, x: Extra) -> Response {
    let (l, _) = match Layout::build(ctx, "Plugs", Some(shop), "plugs").await {
        Ok(v) => v,
        Err(r) => return r,
    };
    let lists = async {
        let d: Vec<Device> = ctx.api.get(&format!("/api/shops/{shop}/devices")).await?;
        let m: Vec<Machine> = ctx.api.get(&format!("/api/shops/{shop}/machines")).await?;
        let a: Vec<Account> = ctx.api.get(&format!("/api/shops/{shop}/accounts")).await?;
        Ok::<_, ApiErr>((d, m, a))
    };
    let (devices, machines, accounts) = match lists.await {
        Ok(v) => v,
        Err(e) => return fail(e),
    };
    let machine_name = |id: Option<i64>| {
        id.and_then(|id| machines.iter().find(|m| m.id == id))
            .map(|m| m.name.clone())
            .unwrap_or_default()
    };
    let rows = devices
        .iter()
        .map(|d| PlugRow {
            id: d.id,
            mac: d.mac.clone(),
            model: d.model.clone().unwrap_or_default(),
            ip: d.last_ip.clone().unwrap_or_default(),
            machine: machine_name(d.machine_id),
            enabled: d.enabled,
            disable_ask: {
                let on = machine_name(d.machine_id);
                let on = if on.is_empty() {
                    "no machine".into()
                } else {
                    on
                };
                format!(
                    "Disable plug {} ({on})? It stops recording until you enable it again.",
                    d.mac
                )
            },
        })
        .collect();
    let account_opts = |current: &str| -> Vec<Opt> {
        let current = if current.is_empty() {
            accounts
                .first()
                .map(|a| a.id.to_string())
                .unwrap_or_default()
        } else {
            current.to_string()
        };
        accounts
            .iter()
            .map(|a| Opt::new(a.id.to_string(), a.login.clone(), &current))
            .collect()
    };
    let machine_opts = |current: &str| -> Vec<Opt> {
        let mut v = vec![Opt::new("", "No machine yet", current)];
        v.extend(
            machines
                .iter()
                .filter(|m| m.active)
                .map(|m| Opt::new(m.id.to_string(), m.name.clone(), current)),
        );
        v
    };
    let mut drivers: Vec<_> = ctx.ui.app.registry.drivers().collect();
    drivers.sort_unstable_by_key(|d| d.id);
    let reg_drivers = drivers
        .into_iter()
        .map(|d| {
            let label = format!("{} ({})", d.models.join(", "), d.id);
            Opt::new(d.id, label, &x.reg.values.driver)
        })
        .collect();
    let found = x
        .found
        .into_iter()
        .map(|f| {
            let registered = f.registered_device_id.is_some();
            let machine = f
                .registered_device_id
                .and_then(|id| devices.iter().find(|d| d.id == id))
                .map(|d| machine_name(d.machine_id))
                .unwrap_or_default();
            FoundRow {
                registered,
                machine,
                driver: f.driver.unwrap_or_default(),
                mac: f.mac,
                ip: f.ip,
                model: f.model,
            }
        })
        .collect();
    let reenter_login = accounts
        .iter()
        .find(|a| a.id == x.reenter)
        .map(|a| a.login.clone())
        .unwrap_or_default();
    let status = if x.scan.status != StatusCode::OK {
        x.scan.status
    } else {
        x.reg.status
    };
    let page = PlugsPage {
        rows,
        has_accounts: !accounts.is_empty(),
        scan_accounts: account_opts(&x.scan.values.account_id),
        reg_accounts: account_opts(&x.reg.values.account_id),
        reg_machines: machine_opts(&x.reg.values.machine_id),
        machine_choices: machine_opts(""),
        reg_drivers,
        found_account: x.scan.values.account_id.parse().unwrap_or(0),
        scan: x.scan,
        reg: x.reg,
        scanned: x.scanned,
        found,
        reenter: x.reenter,
        reenter_login,
        l,
    };
    render(status, &page)
}

pub async fn page(ctx: Ctx, Path(shop): Path<i64>) -> Response {
    show(&ctx, shop, Extra::default()).await
}

#[derive(Deserialize)]
pub struct ScanForm {
    #[serde(default)]
    account_id: String,
    #[serde(default)]
    target: String,
}

/// Empty → the whole network; otherwise one IPv4 address (data-model.md "Validation done in
/// the UI").
fn scan_target(raw: &str) -> Result<Option<String>, ApiErr> {
    let t = raw.trim();
    if t.is_empty() {
        return Ok(None);
    }
    t.parse::<std::net::Ipv4Addr>()
        .map(|ip| Some(ip.to_string()))
        .map_err(|_| {
            ApiErr::field(
                "target",
                "Enter one plug's IPv4 address, such as 192.168.1.50, or leave it empty to scan the whole network.",
            )
        })
}

pub async fn scan(ctx: Ctx, Path(shop): Path<i64>, Form(form): Form<ScanForm>) -> Response {
    let values = ScanValues {
        account_id: form.account_id.clone(),
        target: form.target.clone(),
    };
    let checked = scan_target(&form.target).and_then(|t| {
        let account = form_id("account_id", &form.account_id)?
            .ok_or_else(|| ApiErr::field("account_id", "Choose the account the plugs use."))?;
        Ok((t, account))
    });
    let (target, account) = match checked {
        Ok(v) => v,
        Err(e) => {
            let x = Extra {
                scan: FormState::refused(values, &e),
                ..Extra::default()
            };
            return show(&ctx, shop, x).await;
        }
    };
    let mut body = json!({ "account_id": account });
    if let Some(t) = target {
        body["target"] = Value::String(t);
    }
    match ctx
        .api
        .post::<Vec<FoundOut>>(&format!("/api/shops/{shop}/scan"), body)
        .await
    {
        Ok(found) => {
            let x = Extra {
                scan: FormState {
                    values,
                    ..FormState::default()
                },
                scanned: true,
                found,
                ..Extra::default()
            };
            show(&ctx, shop, x).await
        }
        Err(e) if re_render(&e) || e.code == "scan_failed" => {
            let x = Extra {
                reenter: if e.code == "password_refused" {
                    account
                } else {
                    0
                },
                scan: FormState::refused(values, &e),
                ..Extra::default()
            };
            show(&ctx, shop, x).await
        }
        Err(e) => fail(e),
    }
}

#[derive(Deserialize)]
pub struct RegisterForm {
    #[serde(default)]
    mac: String,
    #[serde(default)]
    ip: String,
    #[serde(default)]
    driver: String,
    #[serde(default)]
    account_id: String,
    #[serde(default)]
    machine_id: String,
}

#[derive(Deserialize)]
struct Created {
    id: i64,
}

pub async fn register(ctx: Ctx, Path(shop): Path<i64>, Form(form): Form<RegisterForm>) -> Response {
    let body = (|| {
        let account = form_id("account_id", &form.account_id)?
            .ok_or_else(|| ApiErr::field("account_id", "Choose the account the plug uses."))?;
        let machine = form_id("machine_id", &form.machine_id)?;
        let ip = form.ip.trim();
        Ok::<_, ApiErr>(json!({
            "mac": form.mac.trim(),
            "driver": form.driver,
            "account_id": account,
            "ip": if ip.is_empty() { None } else { Some(ip) },
            "machine_id": machine,
        }))
    })();
    let r = match body {
        Ok(b) => {
            ctx.api
                .post::<Created>(&format!("/api/shops/{shop}/devices"), b)
                .await
        }
        Err(e) => Err(e),
    };
    match r {
        Ok(d) => see_other(&format!("/shops/{shop}/status#device-{}", d.id)),
        Err(e) if re_render(&e) => {
            let values = RegisterValues {
                mac: form.mac,
                ip: form.ip,
                driver: form.driver,
                account_id: form.account_id,
                machine_id: form.machine_id,
            };
            let x = Extra {
                reg: FormState::refused(values, &e),
                ..Extra::default()
            };
            show(&ctx, shop, x).await
        }
        Err(e) => fail(e),
    }
}

async fn set_enabled(ctx: Ctx, id: i64, on: bool) -> Response {
    let action = if on { "enable" } else { "disable" };
    match ctx
        .api
        .post::<Device>(&format!("/api/devices/{id}/{action}"), json!({}))
        .await
    {
        Ok(d) => see_other(&format!("/shops/{}/plugs", d.shop_id)),
        Err(e) => fail(e),
    }
}

/// `POST /plugs/{id}/enable` (AS3-4).
pub async fn enable(ctx: Ctx, Path(id): Path<i64>) -> Response {
    set_enabled(ctx, id, true).await
}

/// `POST /plugs/{id}/disable`, after the page's confirm step (AS3-4).
pub async fn disable(ctx: Ctx, Path(id): Path<i64>) -> Response {
    set_enabled(ctx, id, false).await
}

#[cfg(test)]
mod tests {
    use super::scan_target;

    #[test]
    fn scan_target_is_empty_or_ipv4() {
        assert_eq!(scan_target("  ").unwrap(), None);
        assert_eq!(
            scan_target(" 10.0.0.7 ").unwrap().as_deref(),
            Some("10.0.0.7")
        );
        for bad in ["plug.local", "10.0.0", "192.168.1.300", "::1"] {
            assert!(scan_target(bad).is_err(), "{bad}");
        }
    }
}
