//! A shop ready to scan and add meters from the Meters page: an account, a machine, and the app on the
//! kit's fake LAN.

use std::sync::Arc;

use app::models::{Account, Machine, User};
use app::services::Clock;
use app::support::fake::{FAKE_DRIVER, MeterState};
use laravel::testing::prelude::*;
use laravel::testing::{TestRequest, TestResponse};

use super::{Kit, PASSWORD, USERNAME, kit};

pub const MAC: &str = "AA:BB:CC:DD:EE:01";
pub const MAC2: &str = "AA:BB:CC:DD:EE:02";
pub const IP: &str = "192.168.1.50";

pub struct MeterShop {
    pub k: Kit,
    pub owner: User,
    pub account: Account,
    pub machine: Machine,
    /// The path of the Meters page.
    pub meters: String,
}

impl MeterShop {
    pub fn add_meter(&self, ip: &str, mac: &str) {
        self.k.lan.add(ip, MeterState::new(mac, USERNAME, PASSWORD));
    }

    pub fn scan_form(&self, app: &Application, target: &str) -> TestRequest {
        app.post(format!("/shops/{}/scan", self.k.shop.id))
            .acting_as(&self.owner)
            .from(&self.meters)
            .form([
                ("account_id", self.account.id.to_string()),
                ("target", target.to_owned()),
            ])
    }

    /// Posts the add-by-hand form; `machine` is blank for none.
    pub fn register(&self, app: &Application, mac: &str, machine: &str) -> TestRequest {
        app.post(&self.meters)
            .acting_as(&self.owner)
            .from(&self.meters)
            .form([
                ("mac", mac.to_owned()),
                ("ip", IP.to_owned()),
                ("driver", FAKE_DRIVER.to_owned()),
                ("account_id", self.account.id.to_string()),
                ("machine_id", machine.to_owned()),
            ])
    }

    pub async fn meters_page(&self, app: &Application) -> TestResponse {
        app.get(&self.meters).acting_as(&self.owner).await
    }

    /// The Meters page as it comes back from a scan, with the meters found in its flash.
    pub async fn scanned(&self, app: &Application, target: &str) -> TestResponse {
        let scanned = self.scan_form(app, target).await;
        scanned.assert_redirect_to(&self.meters);
        self.after(app, &scanned).await
    }

    /// The Meters page that follows `before`, with what it flashed.
    pub async fn after(&self, app: &Application, before: &TestResponse) -> TestResponse {
        app.get(&self.meters)
            .acting_as(&self.owner)
            .with_cookies_from(before)
            .await
    }
}

/// An owner, a shop with one account and one machine, and the fake LAN wired into the app.
pub async fn meter_shop(app: &Application) -> MeterShop {
    let k = kit().await;
    app.swap(k.drivers.clone());
    app.swap(k.scans.clone());
    app.swap(k.secrets.clone());
    app.swap(k.recorder.clone());
    app.swap_as(k.clock.clone() as Arc<dyn Clock>);
    let owner = User::find(k.owner).await.unwrap().unwrap();
    let account = k.account(k.shop.id, USERNAME).await;
    let machine = Machine::factory().recycle(&k.shop).create().await.unwrap();
    let meters = format!("/shops/{}/meters", k.shop.id);
    MeterShop {
        k,
        owner,
        account,
        machine,
        meters,
    }
}
