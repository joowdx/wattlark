//! The Meters page and its forms, and meters that a shop has already.

use app::actions::accounts::{self, NewAccount};
use app::models::MeterChannel;
use app::services::{Secret, SecretBox};
use app::support::fake::{FAKE_DRIVER, FakeMeter, MeterState};
use app::support::transaction;
use chromiumoxide::cdp::browser_protocol::emulation::{MediaFeature, SetEmulatedMediaParams};
use laravel::str::Uuid;
use serde_json::{Value, json};

use super::{Api, OVERLAY, Tab, button, eventually, id, pump, q};

pub const ADD_METER: &str = "Add meter";
/// What the meters with a password of their own take.
pub const OWN_PASSWORD: &str = "own-Secret-51c2";
/// What the owner changed it to in the maker's app.
pub const CHANGED_PASSWORD: &str = "changed-in-the-app-1";
/// A private address where nothing is in any test.
pub const NOWHERE: &str = "10.254.254.9";

impl Api {
    /// Saves an account, as the first meter that uses it does.
    pub async fn save_account(&self, shop: Uuid, username: &str, password: &str) -> Uuid {
        let new = NewAccount {
            vendor: FAKE_DRIVER.into(),
            username: username.into(),
            password: Secret::new(password.into()),
        };
        let secrets = SecretBox::from_bytes([7; 32]);
        transaction::write(async || {
            accounts::create(self.owner().id, shop, &new, &secrets, self.now()).await
        })
        .await
        .unwrap()
        .id
    }

    /// A meter of the shop that signs in with `account`.
    pub async fn meter_in(
        &self,
        shop: Uuid,
        account: Uuid,
        (ip, mac): (&str, &str),
        machine: Option<Uuid>,
    ) -> Uuid {
        if self.lan.meter_at(ip).is_none() {
            self.add_meter(ip, mac);
        }
        let sign_in = json!({ "account_id": account });
        self.registered(shop, (ip, mac), sign_in, machine).await
    }

    /// A meter of the shop of another model, with these machines on its first channels.
    pub async fn model_in(
        &self,
        shop: Uuid,
        model: &str,
        (ip, mac): (&str, &str),
        machines: &[Uuid],
    ) -> (Uuid, FakeMeter) {
        let fake = self.lan.add(ip, MeterState::of(model, mac, OWN_PASSWORD));
        let sign_in = json!({ "password": OWN_PASSWORD });
        let meter = self.registered(shop, (ip, mac), sign_in, None).await;
        let mut channels = Vec::new();
        for (number, machine) in (1..).zip(machines) {
            let channel = channel_at(meter, number).await;
            channels.push(json!({ "id": channel, "machine_id": machine }));
        }
        if !channels.is_empty() {
            let body = json!({ "channels": channels });
            self.put(&format!("/api/meters/{meter}/channels"), body)
                .await
                .assert_ok();
        }
        (meter, fake)
    }

    async fn registered(
        &self,
        shop: Uuid,
        (ip, mac): (&str, &str),
        mut body: Value,
        machine: Option<Uuid>,
    ) -> Uuid {
        body["ip"] = json!(ip);
        body["mac"] = json!(mac);
        body["machine_id"] = json!(machine);
        let added = self.post(&format!("/api/shops/{shop}/meters"), body).await;
        assert_eq!(added.status().as_u16(), 201, "{}", added.text());
        id(&added)
    }
}

/// Changes the password of a meter in its app, and waits until the recorder is refused.
pub async fn the_password_is_refused(t: &Api, meter: &FakeMeter) {
    meter.set(|m| m.password = CHANGED_PASSWORD.into());
    let _clock = pump(&t.clock);
    let refused = "SELECT (SELECT count(*) FROM vendor_accounts WHERE status = 'needs_password')
        + (SELECT count(*) FROM meters WHERE password_status = 'needs_password')";
    assert_eq!(eventually(refused, 1).await, 1, "nothing was refused");
}

/// Channel `number` of a meter that was added.
pub async fn channel_at(meter: Uuid, number: i64) -> Uuid {
    MeterChannel::query()
        .filter(MeterChannel::meter_id.eq(meter))
        .filter(MeterChannel::number.eq(number))
        .first()
        .await
        .unwrap()
        .expect("the channel")
        .id
}

/// A meter in the list of Add meter, as a CSS selector.
pub fn found(mac: &str) -> String {
    format!("{OVERLAY} li[data-mac='{mac}']")
}

/// A meter on the page itself: the button that opens its details.
pub fn meter_row(meter: Uuid) -> String {
    q(&format!("main li#meter-{meter} button"))
}

/// One channel in the details of its meter, as a CSS selector.
pub fn channel_part(channel: Uuid) -> String {
    format!("{OVERLAY} [data-channel='{channel}']")
}

impl Tab {
    /// Waits until the form over the page is called `title` and stands still.
    pub async fn titled(&self, title: &str) {
        self.must(
            format!(
                "document.querySelector('{OVERLAY} [data-slot$=-title]')?.textContent === {title:?}"
            ),
            &format!("no form called {title}"),
        )
        .await;
        self.still().await;
    }

    pub async fn focused(&self, el: &str, what: &str) {
        self.must(
            format!("document.activeElement === ({el})"),
            &format!("{what} has no focus"),
        )
        .await;
    }

    /// Whether the text of `el` comes to hold all of `parts`.
    pub async fn holds(&self, el: &str, parts: &[&str]) {
        for part in parts {
            self.must(
                format!("({el})?.textContent.includes({part:?}) === true"),
                &format!("{part:?} is not there"),
            )
            .await;
        }
    }

    pub async fn does_not_hold(&self, el: &str, part: &str) {
        let there = self
            .js(format!("({el}).textContent.includes({part:?})"))
            .await;
        assert_eq!(there, false, "{part:?} is there");
    }

    /// Opens Add meter and waits for what the scan tells.
    pub async fn look_for_meters(&self, summary: &str) {
        self.open_form(&button("main", ADD_METER), ADD_METER).await;
        self.summary(summary).await;
    }

    /// What the scan told, or that it still looks.
    pub async fn summary(&self, words: &str) {
        self.must(
            format!(
                "{}?.textContent === {words:?}",
                q(&format!("{OVERLAY} [role=status]"))
            ),
            &format!("the scan does not say {words:?}"),
        )
        .await;
    }

    /// Opens what the meter found needs, which is called by its model.
    pub async fn choose_found(&self, mac: &str, model: &str) {
        self.click(&button(&found(mac), "Add")).await;
        self.titled(model).await;
    }

    pub async fn save_new_meter(&self) {
        self.click(&button(OVERLAY, "Add")).await;
    }

    /// Done, and the form is gone.
    pub async fn done(&self) {
        self.click(&button(OVERLAY, "Done")).await;
        self.form_closed().await;
    }

    /// As a device set to `scheme`, light or dark.
    pub async fn prefers(&self, scheme: &str) {
        let media = SetEmulatedMediaParams::builder()
            .feature(MediaFeature::new("prefers-color-scheme", scheme))
            .build();
        self.page.execute(media).await.expect("colour scheme");
    }
}
