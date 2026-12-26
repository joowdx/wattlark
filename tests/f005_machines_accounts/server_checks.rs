//! What the server checks whichever page sent the form: JSON writes, unknown records, bad fields.

use super::*;

/// The page's own requests: Inertia sends JSON, the `<Form>` fields as text.
#[laravel::test]
async fn f005_as3_inertia_json_writes_are_taken(app: Application) {
    let s = scene(&app).await;
    let (a, p) = s.metered().await;
    let b = s.machine("Washer 2").await;
    let list = s.machines();
    let send = async |method: &str, path: String, body: Value| {
        let request = match method {
            "patch" => app.patch(&path),
            _ => app.put(&path),
        };
        request
            .acting_as(&s.user)
            .from(&list)
            .header("x-inertia", "true")
            .header("content-type", "application/json")
            .body(body.to_string())
            .await
            .assert_status(303)
            .assert_redirect_to(&list)
            .assert_session_missing("errors");
    };
    send(
        "patch",
        format!("/machines/{}", a.id),
        json!({ "name": "Washer A", "active": "0" }),
    )
    .await;
    let stored = Machine::find(a.id).await.unwrap().unwrap();
    assert_eq!((stored.name.as_str(), stored.active), ("Washer A", false));

    send(
        "put",
        format!("/machines/{}/channel", b.id),
        json!({ "channel_id": app::support::fake::channel_of(p.id, 1), "move": true }),
    )
    .await;
    send(
        "put",
        format!("/machines/{}/channel", b.id),
        json!({ "channel_id": null, "move": false }),
    )
    .await;
    assert_eq!(
        last_audit(3).await,
        [
            "assignment/unassign",
            "assignment/assign",
            "assignment/unassign"
        ]
    );
}

#[laravel::test]
async fn f005_manage_pages_of_an_unknown_shop_or_machine_are_not_found(app: Application) {
    let s = scene(&app).await;
    for path in ["/shops/999/machines", "/shops/999/meters"] {
        app.get(path).acting_as(&s.user).await.assert_not_found();
    }
    app.patch("/machines/999")
        .acting_as(&s.user)
        .form([("name", "X"), ("active", "1")])
        .await
        .assert_not_found();
    app.put("/machines/999/channel")
        .acting_as(&s.user)
        .form([("channel_id", "")])
        .await
        .assert_not_found();
    app.put("/accounts/999/password")
        .acting_as(&s.user)
        .form([("password", "pw")])
        .await
        .assert_not_found();
}

#[laravel::test]
async fn f005_blank_and_long_fields_refused_by_the_server(app: Application) {
    let s = scene(&app).await;
    let (m, _) = s.metered().await;
    let account = s.k.account(s.k.shop.id, USERNAME).await;
    let long = "a".repeat(101);
    let too_long_login = "a".repeat(255);
    let (machines, meters) = (s.machines(), s.meters());
    let add_machine = machines.clone();
    let edit_machine = format!("/machines/{}", m.id);
    s.put_meter(IP, MAC, PASSWORD);
    let password = format!("/accounts/{}/password", account.id);
    // (page, method, path, form, the field refused)
    type Case<'a> = (&'a str, &'a str, &'a str, Vec<(&'a str, &'a str)>, &'a str);
    let cases: [Case; 9] = [
        (
            &machines,
            "post",
            &add_machine,
            vec![("name", ""), ("kind", "washer")],
            "name",
        ),
        (
            &machines,
            "post",
            &add_machine,
            vec![("name", &long), ("kind", "washer")],
            "name",
        ),
        (
            &machines,
            "patch",
            &edit_machine,
            vec![("name", ""), ("active", "1")],
            "name",
        ),
        (
            &meters,
            "post",
            &meters,
            vec![
                ("mac", MAC),
                ("ip", IP),
                ("username", ""),
                ("password", "pw"),
            ],
            "username",
        ),
        (
            &meters,
            "post",
            &meters,
            vec![
                ("mac", MAC),
                ("ip", IP),
                ("username", &too_long_login),
                ("password", "pw"),
            ],
            "username",
        ),
        (
            &meters,
            "post",
            &meters,
            vec![
                ("mac", MAC),
                ("ip", IP),
                ("username", "other@example.test"),
                ("password", ""),
            ],
            "password",
        ),
        (
            &meters,
            "post",
            &meters,
            vec![("mac", MAC), ("ip", "")],
            "ip",
        ),
        (
            &meters,
            "put",
            &password,
            vec![("password", "")],
            "password",
        ),
        (
            &machines,
            "put",
            &format!("/machines/{}/channel", m.id),
            vec![("channel_id", "meter one")],
            "channel_id",
        ),
    ];
    let before = audit_count().await;
    for (page, method, path, form, field) in cases {
        let request = match method {
            "post" => app.post(path),
            "patch" => app.patch(path),
            _ => app.put(path),
        };
        let page = request
            .acting_as(&s.user)
            .from(page)
            .form(form.clone())
            .follow_redirects()
            .await
            .assert_inertia();
        assert!(
            page.prop(&format!("errors.{field}")).is_some(),
            "{method} {path} {form:?}: {}",
            errors(&page)
        );
    }
    assert_eq!(audit_count().await, before);
}
