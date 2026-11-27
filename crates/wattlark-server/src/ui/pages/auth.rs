//! Sign-in, sign-out, first-run setup and the start page (005 US6, US1 AS1-1/AS1-2).

use askama::Template;
use axum::extract::{Form, Query, State};
use axum::http::{HeaderValue, StatusCode, header};
use axum::response::Response;
use serde::Deserialize;
use serde_json::json;

use super::{Ctx, FormState, Layout, Shop, Visitor, fail, re_render, render, safe_next, see_other};
use crate::ui::Ui;
use crate::ui::client::ApiErr;

fn with_cookie(mut res: Response, cookie: Option<HeaderValue>) -> Response {
    if let Some(c) = cookie {
        res.headers_mut().insert(header::SET_COOKIE, c);
    }
    res
}

fn owner_ready(ui: &Ui) -> bool {
    *ui.app.owner_ready.borrow()
}

// ---- Sign-in ----

#[derive(Default)]
pub struct LoginValues {
    pub login: String,
    pub next: String,
}

#[derive(Template)]
#[template(path = "login.html")]
pub struct LoginPage {
    pub l: Layout,
    pub f: FormState<LoginValues>,
}

#[derive(Deserialize)]
pub struct NextQuery {
    #[serde(default)]
    next: String,
}

pub async fn login_form(State(ui): State<Ui>, Query(q): Query<NextQuery>) -> Response {
    if !owner_ready(&ui) {
        return see_other("/setup");
    }
    let f = FormState {
        values: LoginValues {
            login: String::new(),
            next: safe_next(&q.next).to_string(),
        },
        ..FormState::default()
    };
    render(
        StatusCode::OK,
        &LoginPage {
            l: Layout::bare("Sign in"),
            f,
        },
    )
}

#[derive(Deserialize)]
pub struct LoginForm {
    login: String,
    password: String,
    #[serde(default)]
    next: String,
}

pub async fn login(v: Visitor, Form(form): Form<LoginForm>) -> Response {
    let next = safe_next(&form.next).to_string();
    let r = v
        .api
        .send(
            axum::http::Method::POST,
            "/api/login",
            Some(json!({ "login": form.login, "password": form.password })),
        )
        .await;
    match r {
        Ok(reply) => with_cookie(see_other(&next), reply.set_cookie),
        Err(e) if re_render(&e) || e.status == StatusCode::UNAUTHORIZED => render(
            e.status,
            &LoginPage {
                l: Layout::bare("Sign in"),
                f: FormState::refused(
                    LoginValues {
                        login: form.login,
                        next,
                    },
                    &e,
                ),
            },
        ),
        Err(e) => fail(e),
    }
}

pub async fn logout(ctx: Ctx) -> Response {
    match ctx
        .api
        .send(axum::http::Method::POST, "/api/logout", None)
        .await
    {
        Ok(reply) => with_cookie(see_other("/login"), reply.set_cookie),
        Err(e) => fail(e),
    }
}

// ---- Setup ----

#[derive(Default)]
pub struct SetupValues {
    pub login: String,
}

#[derive(Template)]
#[template(path = "setup.html")]
pub struct SetupPage {
    pub l: Layout,
    pub f: FormState<SetupValues>,
}

#[derive(Template)]
#[template(path = "setup_remote.html")]
pub struct SetupRemotePage {
    pub l: Layout,
}

/// Which page `GET /setup` shows is display only; the API enforces the rules (research R7a).
pub async fn setup_form(v: Visitor) -> Response {
    if owner_ready(&v.ui) {
        return see_other("/login");
    }
    if !v.api.peer().ip().is_loopback() {
        return render(
            StatusCode::OK,
            &SetupRemotePage {
                l: Layout::bare("Setup"),
            },
        );
    }
    render(
        StatusCode::OK,
        &SetupPage {
            l: Layout::bare("Setup"),
            f: FormState::default(),
        },
    )
}

#[derive(Deserialize)]
pub struct SetupForm {
    login: String,
    password: String,
    password2: String,
}

pub async fn setup(v: Visitor, Form(form): Form<SetupForm>) -> Response {
    let values = SetupValues {
        login: form.login.clone(),
    };
    let refused = |e: ApiErr, values| {
        render(
            e.status,
            &SetupPage {
                l: Layout::bare("Setup"),
                f: FormState::refused(values, &e),
            },
        )
    };
    if form.password != form.password2 {
        return refused(
            ApiErr::field("password2", "The two passwords do not match."),
            values,
        );
    }
    let r = v
        .api
        .send(
            axum::http::Method::POST,
            "/api/setup",
            Some(json!({ "login": form.login, "password": form.password })),
        )
        .await;
    match r {
        Ok(reply) => with_cookie(see_other("/shops/new"), reply.set_cookie),
        Err(e) if e.code == "already_set_up" => see_other("/login"),
        Err(e) if re_render(&e) => refused(e, values),
        Err(e) => fail(e),
    }
}

// ---- Start page ----

/// No owner → setup; signed in → the first shop's status, or adding a shop.
pub async fn root(ctx: Ctx) -> Response {
    match ctx.api.get::<Vec<Shop>>("/api/shops").await {
        Ok(shops) => match shops.first() {
            Some(s) => see_other(&format!("/shops/{}/status", s.id)),
            None => see_other("/shops/new"),
        },
        Err(e) => fail(e),
    }
}
