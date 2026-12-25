//! Adding a shop (005 AS1-3), its settings (AS3-6) and the old addresses (006 US2-AS2).

use super::*;

#[laravel::test]
async fn f005_as1_3_add_shop_with_zone_becomes_current(app: Application) {
    let owner = User::factory().create().await.unwrap();
    open(&app, &owner, "/shops/new")
        .await
        .component("Shops/Create")
        .contains("time_zones", "Asia/Manila")
        .contains("time_zones", "UTC");

    app.post("/shops")
        .acting_as(&owner)
        .from("/shops/new")
        .form([("name", "Main"), ("time_zone", "Mars/Base")])
        .await
        .assert_redirect_back_with_errors(&["time_zone"])
        .assert_session_has_input("name", "Main");

    let r = app
        .post("/shops")
        .acting_as(&owner)
        .from("/shops/new")
        .form([("name", "Main"), ("time_zone", "Asia/Manila")])
        .await;
    let shop = Shop::query()
        .filter(Shop::name.eq("Main".to_owned()))
        .first()
        .await
        .unwrap()
        .expect("the shop is stored");
    r.assert_redirect_to(format!("/shops/{}/status", shop.id));
    // The new shop is the current one on its status page.
    app.post("/shops")
        .acting_as(&owner)
        .form([("name", "Second"), ("time_zone", "UTC")])
        .follow_redirects()
        .await
        .assert_inertia()
        .component("Status")
        .equals("currentShop.name", "Second")
        .equals("currentShop.time_zone", "UTC");
}

#[laravel::test]
async fn f005_as1_3_a_taken_shop_name_is_refused_beside_the_name(app: Application) {
    let f = fixture(&app).await;
    app.post("/shops")
        .acting_as(&f.owner)
        .from("/shops/new")
        .form([("name", "Main"), ("time_zone", ZONE)])
        .follow_redirects()
        .await
        .assert_inertia()
        .component("Shops/Create")
        .has("errors.name")
        .equals("errors._code", "name_taken");
}

#[laravel::test]
async fn f005_as3_6_settings_invalid_values_refused_beside_field(app: Application) {
    let f = fixture(&app).await;
    let path = format!("/shops/{}/settings", f.shop.id);
    let target = format!("/shops/{}", f.shop.id);

    open(&app, &f.owner, &path)
        .await
        .component("Shops/Settings")
        .equals("currentShop.name", "Main")
        .equals("currentShop.time_zone", ZONE)
        .equals("currentShop.gap_threshold_s", 10)
        .contains("time_zones", "Europe/Berlin");

    let save = |form: [(&'static str, &'static str); 3]| {
        app.patch(target.clone())
            .acting_as(&f.owner)
            .from(path.as_str())
            .form(form)
            .follow_redirects()
    };
    let page = save([
        ("name", "Main"),
        ("time_zone", ZONE),
        ("gap_threshold_s", "2"),
    ])
    .await
    .assert_inertia();
    page.component("Shops/Settings")
        .satisfies("errors.gap_threshold_s", |e: String| e.contains(GAP_WORDS))
        .equals("old.gap_threshold_s", "2");

    save([
        ("name", "Main"),
        ("time_zone", "Mars/Olympus"),
        ("gap_threshold_s", "10"),
    ])
    .await
    .assert_inertia()
    .has("errors.time_zone");

    // Not a number.
    save([
        ("name", "Main"),
        ("time_zone", ZONE),
        ("gap_threshold_s", "ten"),
    ])
    .await
    .assert_inertia()
    .satisfies("errors.gap_threshold_s", |e: String| e.contains(GAP_WORDS));

    // The new gap reloads the meter's poller, which may record its account's state too.
    let shop_changes = async || {
        app::models::AuditEntry::query()
            .filter(app::models::AuditEntry::entity.eq("shop"))
            .count()
            .await
            .unwrap()
    };
    let before = shop_changes().await;
    let r = app
        .patch(target.clone())
        .acting_as(&f.owner)
        .from(path.as_str())
        .form([
            ("name", "Main Street"),
            ("time_zone", "Europe/Berlin"),
            ("gap_threshold_s", "30"),
        ])
        .await;
    r.assert_redirect_to(path.as_str());
    let page = app
        .get(path.as_str())
        .with_cookies_from(&r)
        .acting_as(&f.owner)
        .await
        .assert_inertia();
    page.missing("errors.name")
        .missing("errors.gap_threshold_s")
        .equals("currentShop.name", "Main Street")
        .equals("currentShop.time_zone", "Europe/Berlin")
        .equals("currentShop.gap_threshold_s", 30)
        .flash("success", "Settings saved.");
    assert_eq!(shop_changes().await, before + 1);
}

#[laravel::test]
async fn f005_as3_changes_refused_when_history_broken_shows_reason(app: Application) {
    let f = fixture(&app).await;
    app.swap(AuditGate::new(false));
    let path = format!("/shops/{}/settings", f.shop.id);
    app.patch(format!("/shops/{}", f.shop.id))
        .acting_as(&f.owner)
        .from(path.as_str())
        .form([
            ("name", "Renamed"),
            ("time_zone", ZONE),
            ("gap_threshold_s", "10"),
        ])
        .follow_redirects()
        .await
        .assert_inertia()
        .equals("errors._code", "audit_broken")
        .satisfies("errors._form", |e: String| {
            e.contains("change history failed verification")
        })
        .equals("currentShop.name", "Main");
}

#[laravel::test]
async fn f005_as3_settings_of_an_unknown_shop_are_not_found(app: Application) {
    let owner = User::factory().create().await.unwrap();
    app.get("/shops/999999/settings")
        .acting_as(&owner)
        .await
        .assert_not_found();
}

#[laravel::test]
async fn f005_blank_and_long_shop_fields_refused_by_the_server(app: Application) {
    let f = fixture(&app).await;
    let long = "a".repeat(101);
    let adding = [
        (vec![("name", ""), ("time_zone", ZONE)], "name"),
        (vec![("name", long.as_str()), ("time_zone", ZONE)], "name"),
        (vec![("name", "Other"), ("time_zone", "")], "time_zone"),
    ];
    for (form, field) in adding {
        app.post("/shops")
            .acting_as(&f.owner)
            .from("/shops/new")
            .form(form)
            .await
            .assert_redirect_back_with_errors(&[field]);
    }
    let settings = format!("/shops/{}", f.shop.id);
    let changing = [
        (vec![("name", ""), ("gap_threshold_s", "10")], "name"),
        (
            vec![("name", "Main"), ("gap_threshold_s", "")],
            "gap_threshold_s",
        ),
    ];
    for (mut form, field) in changing {
        form.push(("time_zone", ZONE));
        app.patch(settings.as_str())
            .acting_as(&f.owner)
            .from(format!("{settings}/settings").as_str())
            .form(form)
            .await
            .assert_redirect_back_with_errors(&[field]);
    }
    assert_eq!(Shop::query().count().await.unwrap(), 1);
}

#[laravel::test]
async fn f006_us2_as2_the_shop_screens_open_after_sign_in(app: Application) {
    let f = fixture(&app).await;
    let shop = f.shop.id;
    for (path, component) in [
        ("/shops/new".to_owned(), "Shops/Create"),
        (format!("/shops/{shop}/status"), "Status"),
        (format!("/shops/{shop}/settings"), "Shops/Settings"),
        (format!("/shops/{shop}/events"), "Events"),
        (
            format!("/shops/{shop}/events?kind=gap&before_id=9"),
            "Events",
        ),
    ] {
        open(&app, &f.owner, &path).await.component(component);
    }
    // Signed out: every bookmark goes through sign-in.
    for path in [
        "new".to_string(),
        format!("{shop}/status"),
        format!("{shop}/settings"),
    ] {
        app.get(format!("/shops/{path}"))
            .await
            .assert_redirect_to("/login");
    }
}

#[laravel::test]
async fn f006_us2_as2_old_asset_addresses_are_gone(app: Application) {
    let owner = User::factory().create().await.unwrap();
    for path in ["/assets/ui.0123abcd.css", "/assets/ui.0123abcd.js"] {
        app.get(path).acting_as(&owner).await.assert_not_found();
    }
}
