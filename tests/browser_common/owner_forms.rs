//! The owner's forms of 016 FR-020 beside the Price list's, for the tests that hold for each.

use app::models::{PaymentCode, PaymentMethod, PaymentMethodVersion, Shop, StockEntry, User};

use super::{Fixture, TAPO_USERNAME, button, records};

pub struct OwnerForm {
    pub path: String,
    /// What opens it, as JavaScript.
    pub opener: String,
    pub title: String,
    /// Its fields in order, as CSS selectors.
    pub fields: Vec<String>,
    /// The field that takes a mistake, and what is typed there.
    pub needs: String,
    pub typed: &'static str,
    /// What is a mistake there.
    pub mistake: &'static str,
    pub save: &'static str,
    /// What it says beside its fields.
    pub says: &'static str,
    /// A machine's form has Done in place of Cancel: its two parts are saved one by one.
    pub done: bool,
}

impl OwnerForm {
    /// Cancel, or Done.
    pub fn way_out(&self) -> &'static str {
        if self.done { "Done" } else { "Cancel" }
    }
}

/// A shop with something for every form to be opened from, and those forms.
pub async fn owner_forms(f: &Fixture) -> Vec<OwnerForm> {
    let shop = Shop::find(f.shop).await.unwrap().expect("the shop");
    let r = records(f).await;
    let entry = StockEntry::factory()
        .recycle(&shop)
        .recycle(&r.product)
        .recycle(&r.ana)
        .create()
        .await
        .unwrap();
    let bpi = method_with_a_code(&shop, &r.ana).await.method_id;
    let path = |page: &str| format!("/shops/{}/{page}", f.shop);
    let form = |path: String, opener: String, title: &str, fields: &[String]| OwnerForm {
        path,
        opener,
        title: title.to_owned(),
        fields: fields.iter().map(|id| format!("[id=\"{id}\"]")).collect(),
        needs: format!("[id=\"{}\"]", fields[0]),
        typed: "Typed here",
        mistake: "",
        save: "Save",
        says: "",
        done: false,
    };
    let ids = |of: &str, names: &[&str]| -> Vec<String> {
        names.iter().map(|name| format!("{of}-{name}")).collect()
    };
    let machine = format!("machine-{}", f.machine);
    let account = format!("account-{}", f.account);
    let ana = format!("attendant-{}", r.ana.id);
    let method = format!("method-{bpi}");
    vec![
        OwnerForm {
            save: "Add the machine",
            says: "As it is labelled on the floor",
            ..form(
                path("machines"),
                button("main", "Add machine"),
                "Add machine",
                &ids("machine", &["name", "kind", "profile"]),
            )
        },
        OwnerForm {
            says: "A change applies from the next cycle",
            done: true,
            ..form(
                path("machines"),
                button("main", "Edit Washer 1"),
                "Edit Washer 1",
                &ids(&machine, &["name", "active", "kind", "profile", "plug"]),
            )
        },
        OwnerForm {
            needs: "#account-username".to_owned(),
            save: "Add the account",
            says: "The email the Tapo app signs in with.",
            ..form(
                path("plugs"),
                button("main", "Add account"),
                "Add account",
                &ids("account", &["vendor", "username", "password"]),
            )
        },
        OwnerForm {
            save: "Save the password",
            says: "The one set in the Tapo app for this account.",
            ..form(
                path("plugs"),
                button(&format!("[id=\"{account}\"]"), "New password"),
                &format!("New password for {}", TAPO_USERNAME),
                &ids(&account, &["password"]),
            )
        },
        OwnerForm {
            typed: "192.168.1.50",
            mistake: "192.168.1",
            save: "Scan the network",
            says: "Leave empty to scan the whole shop network.",
            ..form(
                path("plugs"),
                button("main", "Scan the network"),
                "Scan the network",
                &ids("scan", &["target"]),
            )
        },
        OwnerForm {
            save: "Add the plug",
            says: "Printed on the plug and shown in the Tapo app.",
            ..form(
                path("plugs"),
                button("main", "Add by hand"),
                "Add a plug by hand",
                &ids("plug", &["mac", "ip", "driver", "account", "machine"]),
            )
        },
        OwnerForm {
            save: "Add the attendant",
            says: "What they type to sign in.",
            ..form(
                path("attendants"),
                button("main", "Add attendant"),
                "Add attendant",
                &ids("attendant", &["username", "password", "confirm"]),
            )
        },
        OwnerForm {
            save: "Save the password",
            says: "Saving signs ana out everywhere.",
            ..form(
                path("attendants"),
                button(&format!("[id=\"{ana}\"]"), "New password"),
                "New password for ana",
                &ids(&ana, &["password", "confirm"]),
            )
        },
        OwnerForm {
            save: "Show a code",
            says: "Shown on every sale made from it",
            ..form(
                path("phones"),
                button("main", "Enrol a device"),
                "Enrol a device",
                &ids("phone", &["name"]),
            )
        },
        OwnerForm {
            save: "Reverse",
            says: "A reversal entry cancels its change to the stock. The entry stays in the history.",
            ..form(
                format!("/items/{}/stock", r.product.id),
                button("main", "Reverse"),
                "Reverse stock entry of Soap",
                &[format!("reverse-{}-note", entry.id)],
            )
        },
        OwnerForm {
            fields: vec!["[id^=void-reason-]".to_owned()],
            needs: "[id^=void-reason-]".to_owned(),
            save: "Void sale",
            says: "The sale leaves the totals once you void it.",
            ..form(
                format!("/shifts/{}", r.shift.id),
                button("main", "Void sale"),
                "Void sale",
                &["void-reason".to_owned()],
            )
        },
        OwnerForm {
            save: "Add",
            says: "This number is not checked with any bank. Compare it with your account.",
            ..form(
                path("payment-methods"),
                button("main", "Name and number"),
                "Add payment method",
                &ids("method", &["name", "number", "reference"]),
            )
        },
        OwnerForm {
            says: "The customer sees it below the name in the code.",
            ..form(
                path("payment-methods"),
                button(&format!("[id=\"{method}\"]"), "Edit"),
                "Edit BPI",
                &ids(&method, &["name", "reference", "full-name"]),
            )
        },
    ]
}

async fn method_with_a_code(shop: &Shop, by: &User) -> PaymentMethodVersion {
    let method = PaymentMethod::factory()
        .recycle(shop)
        .create()
        .await
        .unwrap();
    let code = PaymentCode::factory()
        .recycle(shop)
        .recycle(&method)
        .recycle(by)
        .create()
        .await
        .unwrap();
    PaymentMethodVersion::factory()
        .recycle(shop)
        .recycle(&method)
        .recycle(by)
        .named("BPI")
        .code(&code)
        .create()
        .await
        .unwrap()
}
