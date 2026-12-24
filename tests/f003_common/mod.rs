//! What the 003 tests share: a `PHP` shop with its owner, attendants `ana` and `ben`, an
//! attendant of another shop, the price list Wash 60.00 / Dry 50.00 / Detergent 15.00, and one
//! active washer and dryer. The shop takes cash and `GCash`, a method that asks for a reference.
#![allow(dead_code)]

pub mod ledger;
pub mod phone;
pub mod shifts;
pub mod voids;

use app::models::{
    ApplianceProfile, AuditEntry, CatalogueItem, ItemKind, LineSpec, Machine, MachineKind, Outcome,
    PaymentMethod, PaymentMethodVersion, PaymentMethodVersionFactory, Sale, Shift,
    ShiftMethodTotal, Shop, User, VoidDecision, VoidRequest,
};
use laravel::model::{create, update};
use laravel::str::Uuid;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::Value;

pub struct Pos {
    pub shop: Shop,
    pub owner: User,
    pub ana: User,
    pub ben: User,
    /// An attendant of a second shop.
    pub stranger: User,
    pub other_shop: Shop,
    pub wash: CatalogueItem,
    pub dry: CatalogueItem,
    pub detergent: CatalogueItem,
    pub washer: Machine,
    pub dryer: Machine,
    pub gcash: PaymentMethodVersion,
}

pub async fn pos() -> Pos {
    let owner = User::factory()
        .state(|u, _| u.username("owner"))
        .create()
        .await
        .unwrap();
    let shop = Shop::factory().create().await.unwrap();
    let other_shop = Shop::factory().create().await.unwrap();
    let attendant = |name: &'static str, shop: &Shop| {
        User::factory()
            .attendant(shop.id)
            .state(move |u, _| u.username(name))
            .create()
    };
    let item = |name: &'static str, kind: ItemKind, price: i64| {
        CatalogueItem::factory()
            .recycle(&shop)
            .of(kind)
            .state(move |i, _| i.name(name))
            .priced(price, owner.id)
            .create()
    };
    let washer = Machine::factory()
        .recycle(&shop)
        .state(|m, _| m.name("Washer 1"))
        .create()
        .await
        .unwrap();
    let dryer = Machine::factory()
        .recycle(&shop)
        .state(|m, _| {
            m.name("Dryer 1")
                .kind(MachineKind::Dryer)
                .profile_id(ApplianceProfile::shipped_id("general-dryer", 1))
        })
        .create()
        .await
        .unwrap();
    Pos {
        ana: attendant("ana", &shop).await.unwrap(),
        ben: attendant("ben", &shop).await.unwrap(),
        stranger: attendant("cora", &other_shop).await.unwrap(),
        wash: item("Wash", ItemKind::Washer, 6_000).await.unwrap(),
        dry: item("Dry", ItemKind::Dryer, 5_000).await.unwrap(),
        detergent: item("Detergent", ItemKind::Service, 1_500).await.unwrap(),
        gcash: method_of(&shop, &owner, "GCash", |v| v).await,
        washer,
        dryer,
        shop,
        other_shop,
        owner,
    }
}

/// A new method of `shop`, on and asking for a reference unless `change` says otherwise.
pub async fn method_of(
    shop: &Shop,
    owner: &User,
    name: &str,
    change: impl FnOnce(PaymentMethodVersionFactory) -> PaymentMethodVersionFactory,
) -> PaymentMethodVersion {
    let method = PaymentMethod::factory()
        .recycle(shop)
        .create()
        .await
        .unwrap();
    let version = PaymentMethodVersion::factory()
        .recycle(shop)
        .recycle(&method)
        .recycle(owner)
        .named(name);
    change(version).create().await.unwrap()
}

pub async fn count(table: &str) -> i64 {
    laravel::db::default_connection()
        .unwrap()
        .query(laravel::db::sqlx::AssertSqlSafe(format!(
            "SELECT count(*) FROM {table}"
        )))
        .scalar::<i64>()
        .await
        .unwrap()
        .unwrap_or(0)
}

impl Pos {
    pub fn path(&self, rest: &str) -> String {
        format!("/shops/{}{rest}", self.shop.id)
    }
}

impl Pos {
    /// Another method of the shop.
    pub async fn method(&self, name: &str) -> PaymentMethodVersion {
        method_of(&self.shop, &self.owner, name, |v| v).await
    }

    /// The owner replaces `old` with a version called `name`, `active` or off, from now on.
    pub async fn changed(
        &self,
        old: &PaymentMethodVersion,
        name: &str,
        active: bool,
    ) -> PaymentMethodVersion {
        let now = app::support::now_ms();
        update!(PaymentMethodVersion::query().filter(PaymentMethodVersion::id.eq(old.id)) {
            superseded_ms: Some(now)
        })
        .await
        .unwrap();
        create!(PaymentMethodVersion {
            shop_id: old.shop_id,
            method_id: old.method_id,
            name: name.to_owned(),
            active,
            asks_reference: old.asks_reference,
            code_id: old.code_id,
            number: old.number.clone(),
            from_ms: now,
            set_by: self.owner.id,
        })
        .await
        .unwrap()
    }
}

/// A sale of one `item` at `unit_price_minor`, stored directly in an open shift of the owner's.
pub async fn past_sale(p: &Pos, item: &CatalogueItem, unit_price_minor: i64) -> Sale {
    let shift = Shift::factory()
        .recycle(&p.shop)
        .recycle(&p.owner)
        .create()
        .await
        .unwrap();
    let line = LineSpec {
        item_id: item.id,
        item_name: item.name.clone(),
        item_kind: item.kind,
        machine_id: match item.kind {
            ItemKind::Washer => Some(p.washer.id),
            ItemKind::Dryer => Some(p.dryer.id),
            ItemKind::Product | ItemKind::Service => None,
        },
        quantity: 1,
        unit_price_minor,
    };
    Sale::factory()
        .recycle(&p.shop)
        .recycle(&shift)
        .recycle(&p.owner)
        .lines(vec![line])
        .create()
        .await
        .unwrap()
}

/// One posted sale line: what the counter's form sends.
#[derive(Clone)]
pub struct Line {
    pub item: Uuid,
    pub machine: Option<Uuid>,
    pub quantity: i64,
    pub shown_minor: i64,
    /// The shop's `GCash`, which pays a sale that has a reference.
    pub gcash: Uuid,
}

impl Pos {
    pub fn counter(&self) -> String {
        self.path("/counter")
    }

    /// `quantity` of `item` at its current price, on the shop's machine of its kind.
    pub async fn line(&self, item: &CatalogueItem, quantity: i64) -> Line {
        let price = item.current_price().await.unwrap().unwrap();
        Line {
            item: item.id,
            machine: match item.kind {
                ItemKind::Washer => Some(self.washer.id),
                ItemKind::Dryer => Some(self.dryer.id),
                ItemKind::Product | ItemKind::Service => None,
            },
            quantity,
            shown_minor: price.price_minor,
            gcash: self.gcash.id,
        }
    }
}

/// The form body of a sale: in cash, or by the shop's `GCash` when there is a reference.
pub fn sale_form(key: &str, reference: Option<&str>, lines: &[Line]) -> Vec<(String, String)> {
    let version = reference.and_then(|_| lines.first()).map(|l| l.gcash);
    paid_form(key, version, reference, lines)
}

/// The form body of a sale paid by a method's `version`, or in cash.
pub fn paid_form(
    key: &str,
    version: Option<Uuid>,
    reference: Option<&str>,
    lines: &[Line],
) -> Vec<(String, String)> {
    let payment = if version.is_some() { "method" } else { "cash" };
    let mut form = vec![
        ("submit_key".to_owned(), key.to_owned()),
        ("payment".to_owned(), payment.to_owned()),
    ];
    if let Some(version) = version {
        form.push(("version_id".to_owned(), version.to_string()));
    }
    if let Some(reference) = reference {
        form.push(("reference".to_owned(), reference.to_owned()));
    }
    for (i, line) in lines.iter().enumerate() {
        let mut field = |name: &str, value: String| {
            form.push((format!("lines[{i}][{name}]"), value));
        };
        field("item_id", line.item.to_string());
        if let Some(machine) = line.machine {
            field("machine_id", machine.to_string());
        }
        field("quantity", line.quantity.to_string());
        field("shown_minor", line.shown_minor.to_string());
    }
    form
}

/// The attendant opens the shop's shift from its phone with a float of 500.00 (010 FR-023). The
/// owner has no shift (011 AS1-8).
pub async fn open_shift(_app: &Application, user: &User, p: &Pos) -> Shift {
    assert!(user.is_attendant(), "only attendants open shifts");
    phone::open(user, p, 50_000).await.unwrap()
}

/// The `submit_key` the browser counter gives `user` (the owner) now.
pub async fn submit_key(app: &Application, user: &User, p: &Pos) -> String {
    let page = app.get(p.counter()).acting_as(user).await.assert_inertia();
    page.prop("submit_key")
        .and_then(|key| key.as_str())
        .expect("the counter gives a submit_key")
        .to_owned()
}

/// Posts `form` as a Counter that showed `shift` open.
pub async fn record(
    app: &Application,
    user: &User,
    p: &Pos,
    shift: &Shift,
    mut form: Vec<(String, String)>,
) -> TestResponse {
    form.push(("shift_id".to_owned(), shift.id.to_string()));
    app.post(p.path("/sales"))
        .acting_as(user)
        .from(&p.counter())
        .form(form)
        .await
}

/// Records a sale with a fresh key and returns it: the owner at the browser counter, an attendant
/// from the shop's phone.
pub async fn sell(
    app: &Application,
    user: &User,
    p: &Pos,
    shift: &Shift,
    reference: Option<&str>,
    lines: &[Line],
) -> Sale {
    if user.is_attendant() {
        let key = laravel::str::random(32);
        return phone::sell(user, shift, &key, reference, lines)
            .await
            .unwrap();
    }
    let key = submit_key(app, user, p).await;
    record(app, user, p, shift, sale_form(&key, reference, lines))
        .await
        .assert_redirect_to(p.counter());
    Sale::query()
        .filter(Sale::submit_key.eq(key))
        .first()
        .await
        .unwrap()
        .expect("the sale is stored")
}

/// Posts a sale and returns the counter it lands on, errors and all.
pub async fn record_page(
    app: &Application,
    user: &User,
    p: &Pos,
    shift: &Shift,
    mut form: Vec<(String, String)>,
) -> laravel::inertia::AssertablePage {
    form.push(("shift_id".to_owned(), shift.id.to_string()));
    app.post(p.path("/sales"))
        .acting_as(user)
        .from(&p.counter())
        .form(form)
        .follow_redirects()
        .await
        .assert_inertia()
}

/// What the method called `name` took, in a page's or an answer's list of methods.
pub fn taken_by(methods: &Value, name: &str) -> i64 {
    let of = |m: &&Value| m["name"] == name;
    let method = methods.as_array().unwrap().iter().find(of);
    method.map_or(0, |m| m["total"]["minor"].as_i64().unwrap())
}

/// What the method called `name` had taken when `shift` closed, as stored then.
pub async fn closing_total(shift: &Shift, name: &str) -> i64 {
    let stored = ShiftMethodTotal::of_shifts([shift.id]).await.unwrap();
    let totals = stored.get(&shift.id).into_iter().flatten();
    totals
        .filter(|t| t.name == name)
        .map(|t| t.total_minor)
        .sum()
}

/// The newest history entry of the row with this id.
pub async fn last_entry(id: Uuid) -> AuditEntry {
    AuditEntry::query()
        .filter(AuditEntry::entity_id.eq(id))
        .order_by(AuditEntry::id.desc())
        .first()
        .await
        .unwrap()
        .unwrap()
}

pub async fn last_sale() -> Sale {
    let newest = Sale::query().order_by(Sale::ts_ms.desc()).first().await;
    newest.unwrap().unwrap()
}

/// The error on a sale line field, like `lines.1.item_id`; line errors are flat keys.
pub fn line_error(page: &laravel::inertia::AssertablePage, key: &str) -> Option<String> {
    page.prop("errors")
        .and_then(|errors| errors.get(key))
        .and_then(|message| message.as_str())
        .map(str::to_owned)
}

/// A void request on `sale` by ana, decided by the owner when `outcome` is given.
pub async fn void(p: &Pos, sale: &Sale, outcome: Option<Outcome>) {
    let now = app::support::now_ms();
    let request = create!(VoidRequest {
        shop_id: p.shop.id,
        sale_id: sale.id,
        reason: "wrong item".to_owned(),
        requested_by: p.ana.id,
        ts_ms: now,
        arrived_ms: now,
        time_certain: true,
    })
    .await
    .unwrap();
    if let Some(outcome) = outcome {
        create!(VoidDecision {
            shop_id: p.shop.id,
            request_id: request.id,
            outcome,
            decided_by: p.owner.id,
            ts_ms: app::support::now_ms(),
        })
        .await
        .unwrap();
    }
}
