//! The 001 API's error body, `{"error", "message", "fields"?}` (001 http-api.md Conventions).
//! Every error answered under `/api` is rewritten into it, whatever raised it.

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
    let (status, body) = body(error);
    (status, Json(body)).into_response()
}

pub fn is_api(request: &Request) -> bool {
    request.path() == "/api" || request.path().starts_with("/api/")
}

fn body(error: &Error) -> (StatusCode, Value) {
    if let Some(refusal) = error.downcast_ref::<Refusal>() {
        let mut body = json!({ "error": refusal.code, "message": refusal.message });
        if let Some(field) = refusal.field {
            body["fields"] = json!({ field: refusal.message });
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
