//! The owner screens' answer to a refused write: back to the form, the refusal under its field
//! (or `_form` for the whole form) and its code under `_code` (005 contracts/ui-pages.md).
//! A refused page load falls through to the `Error` page.

use laravel::http::{Method, StatusCode};
use laravel::prelude::*;
use laravel::validation::InvalidInput;

use crate::actions::Refusal;
use crate::http::api_errors;
use crate::http::handlers::sessions;
use crate::http::resources::labels;

pub fn refused(refusal: &Refusal, request: &Request, _: StatusCode) -> Option<Response> {
    if api_errors::is_api(request) || matches!(*request.method(), Method::GET | Method::HEAD) {
        return None;
    }
    let mut errors = InvalidInput::new();
    match &refusal.field {
        Some(field) => errors.add(field.as_ref(), &refusal.message),
        None => errors.add("_form", labels::error(refusal.code)),
    };
    errors.add("_code", refusal.code);
    // There is no setup form to go back to any more (023 AS3-3).
    let to = match refusal.code {
        "already_set_up" => Redirect::route(sessions::create, ()),
        _ => Redirect::back(),
    };
    Some(to.with_errors(errors).with_input(request).into_response())
}
