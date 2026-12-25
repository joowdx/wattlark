//! Ana's open shift in the shop with services, and the sales her tablet records in it.

use app::models::{PhoneRecord, ServicePhoto};
use laravel::http::client::Attachment;
use laravel::testing::TestRequest;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

use super::f018::f014::f010::APP;
use super::f018::f014::f010::f003::last_sale;
use super::f018::f014::f013::ask;
use super::f018::f014::{Kit, MINUTE, Signed, hour, key, opening, outcomes};
use super::f018::{holds, in_cash, line};
use super::{Services, asking, services, with_photos};

pub struct Shoes {
    pub kit: Kit,
    pub ana: Signed,
    pub sells: Services,
    pub from: i64,
}

pub async fn shoes(app: &Application) -> Shoes {
    let (kit, ana, from) = hour(app).await;
    let sells = services(&kit).await;
    let open = ana.record(1, "shift_open", from, opening());
    assert_eq!(outcomes(app, &[open]).await, ["stored"]);
    Shoes {
        kit,
        ana,
        sells,
        from,
    }
}

impl Shoes {
    /// Record `seq`, a sale of `lines` in cash with a customer's name or none.
    pub fn sale(&self, seq: i64, lines: &[Value], name: Option<&str>) -> Value {
        let mut sale = in_cash(lines);
        sale["shift"] = json!({ "key": key(1) });
        let mut record = self.ana.record(seq, "sale", self.from + seq * MINUTE, sale);
        if let Some(name) = name {
            record["name"] = json!(name);
        }
        record
    }

    /// One Shoe cleaning that asked for a photo and a name as said.
    pub fn shoes(&self, photo: &str, name: &str) -> Value {
        asking(line(&self.sells.shoes, 1, 25_000, &[]), photo, name, false)
    }

    /// One Fresh pair whose Shoe cleaning asked for a photo and a name as said.
    pub fn pair(&self, photo: &str, name: &str) -> Value {
        let parts = [
            asking(holds(&self.sells.shoes, 1), photo, name, false),
            holds(&self.kit.pos.detergent, 1),
        ];
        line(&self.sells.package, 1, 30_000, &parts)
    }

    /// Sends `record` while Ana waits, and gives the one result.
    pub async fn answer(&self, app: &Application, record: &Value) -> Value {
        let response = ask(app, &self.ana.token, record).await;
        response.assert_ok();
        response.json()["results"][0].clone()
    }

    /// The owner takes or refuses the held record `seq`.
    pub async fn decide(&self, app: &Application, seq: i64, outcome: &str) {
        let (outcome, anyway) = match outcome {
            "accept_anyway" => ("accept", "true"),
            outcome => (outcome, "false"),
        };
        app.post(format!("/held/{}/decision", held(seq).await.id))
            .acting_as(&self.kit.pos.owner)
            .from(&self.kit.pos.path("/held"))
            .form([
                ("outcome", outcome),
                ("reason", "Asked ana"),
                ("anyway", anyway),
            ])
            .follow_redirects()
            .await;
    }
}

pub async fn held(seq: i64) -> PhoneRecord {
    let record = PhoneRecord::query().filter(PhoneRecord::seq.eq(seq));
    record.first_or_fail().await.unwrap()
}

/// Delivers `photo` of the sale of record `seq` from the tablet with `token`, nobody signed in.
pub fn deliver(app: &Application, token: &str, seq: i64, photo: &[u8]) -> TestRequest {
    app.post("/api/attendant/v1/service-photos")
        .header("x-wattlark-app", APP)
        .header("x-wattlark-phone", token)
        .form([("key", key(seq))])
        .attach("photo", Attachment::from_data(photo.to_vec(), "photo.jpg"))
}

/// Record 2: a sale with one line for each of `lines`, each with those photos. The files are not
/// sent.
pub async fn sold(app: &Application, lines: &[&[&[u8]]]) -> (Shoes, Vec<ServicePhoto>) {
    let f = shoes(app).await;
    let line = |photos: &&[&[u8]]| {
        let photos: Vec<(&[u8], i64)> = photos.iter().map(|photo| (*photo, 1_000)).collect();
        with_photos(f.shoes("required", "no"), &photos)
    };
    let lines: Vec<Value> = lines.iter().map(line).collect();
    assert_eq!(outcomes(app, &[f.sale(2, &lines, None)]).await, ["stored"]);
    let photos = ServicePhoto::of_sales([last_sale().await.id]).await;
    (f, photos.unwrap())
}
