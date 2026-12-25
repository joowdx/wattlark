//! The 001 API's error body, `{"error", "message", "fields"?}` (001 http-api.md Conventions), and
//! the attendant API's, `{"code", "message", "errors"?}` (010 attendant-api.md Errors). Every
//! error answered under `/api` is rewritten into one of them, whatever raised it.

use laravel::Error;
use laravel::http::StatusCode;
use laravel::prelude::*;
use laravel::validation::InvalidInput;
use serde_json::{Map, Value, json};

use crate::actions::Refusal;

pub fn respond(response: Response, error: &Error, request: &Request) -> Response {
    if !is_api(request) {
        return response;
    }
    if is_attendant_api(request) {
        let (status, body) = attendant_body(error);
        let mut rewritten = (status, Json(body))
            .into_response()
            .with_header("x-wattlark-api", "1");
        if let Some(wait) = response.headers().get("retry-after") {
            rewritten.headers_mut().insert("retry-after", wait.clone());
        }
        return rewritten;
    }
    let (status, body) = body(error);
    (status, Json(body)).into_response()
}

fn is_attendant_api(request: &Request) -> bool {
    request.path().starts_with("/api/attendant/")
}

/// The status and body of `error` on the attendant API.
pub fn attendant_body(error: &Error) -> (StatusCode, Value) {
    let unprocessable = StatusCode::UNPROCESSABLE_ENTITY;
    if let Some(refusal) = error.downcast_ref::<Refusal>() {
        let mut body = json!({ "code": refusal.code, "message": refusal.message });
        if let Some(field) = &refusal.field {
            body["errors"] = json!({ field.as_ref(): [refusal.message] });
        }
        let status = if refusal.code == "invalid" {
            unprocessable
        } else {
            error.status()
        };
        return (status, body);
    }
    if let Some(invalid) = error.downcast_ref::<InvalidInput>() {
        let mut errors = invalid.errors().clone();
        // A sale priced from a stale list: the app refreshes its catalogue and keeps the draft.
        let stale = errors
            .shift_remove("_code")
            .is_some_and(|codes| codes.iter().any(|c| c == "price_changed"));
        let message = errors
            .values()
            .flatten()
            .next()
            .map_or("invalid input", String::as_str);
        let (status, code) = if stale {
            (StatusCode::CONFLICT, "price_changed")
        } else {
            (unprocessable, "invalid")
        };
        let body = json!({ "code": code, "message": message, "errors": errors });
        return (status, body);
    }
    let status = error.status();
    let (code, message) = match status.as_u16() {
        400 | 422 => ("invalid", "invalid input"),
        401 => ("no_session", "sign in again"),
        403 => ("forbidden", "not allowed"),
        404 => ("not_found", "not found"),
        429 => ("throttled", "too many attempts; wait a minute"),
        _ if status.is_server_error() => ("internal", "the shop server failed"),
        _ => ("error", "request refused"),
    };
    let status = if status.as_u16() == 400 {
        unprocessable
    } else {
        status
    };
    (status, json!({ "code": code, "message": message }))
}

pub fn is_api(request: &Request) -> bool {
    request.path() == "/api" || request.path().starts_with("/api/")
}

fn body(error: &Error) -> (StatusCode, Value) {
    if let Some(refusal) = error.downcast_ref::<Refusal>() {
        let mut body = json!({ "error": refusal.code, "message": refusal.message });
        if let Some(field) = &refusal.field {
            body["fields"] = json!({ field.as_ref(): refusal.message });
        }
        return (error.status(), body);
    }
    if let Some(invalid) = error.downcast_ref::<InvalidInput>() {
        let fields: Map<String, Value> = invalid
            .errors()
            .iter()
            .filter_map(|(field, messages)| Some((field.clone(), json!(messages.first()?))))
            .collect();
        let message = fields
            .values()
            .next()
            .and_then(Value::as_str)
            .unwrap_or("invalid input")
            .to_owned();
        let body = json!({ "error": "invalid", "message": message, "fields": fields });
        return (StatusCode::BAD_REQUEST, body);
    }
    let status = error.status();
    let code = match status.as_u16() {
        400 | 422 => "invalid",
        401 => "unauthenticated",
        403 => "forbidden",
        404 => "not_found",
        405 => "method_not_allowed",
        409 => "conflict",
        429 => "rate_limited",
        _ if status.is_server_error() => "internal",
        _ => "error",
    };
    let status = if status.as_u16() == 422 {
        StatusCode::BAD_REQUEST
    } else {
        status
    };
    let message = status.canonical_reason().unwrap_or("error").to_lowercase();
    (status, json!({ "error": code, "message": message }))
}
