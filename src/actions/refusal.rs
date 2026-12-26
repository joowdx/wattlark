use std::borrow::Cow;

use laravel::http::StatusCode;

/// A use case refused for a reason the caller can fix (001 http-api.md Conventions): a taken
/// name, a meter assigned elsewhere. The API shows `code`; a form shows `message` under `field`.
#[derive(Debug, thiserror::Error)]
#[error("{message}")]
pub struct Refusal {
    pub code: &'static str,
    pub field: Option<Cow<'static, str>>,
    pub message: String,
}

impl Refusal {
    /// `409 code`, shown under `field` on a form.
    pub fn conflict(
        code: &'static str,
        field: impl Into<Cow<'static, str>>,
        message: impl Into<String>,
    ) -> laravel::Error {
        Self::at(StatusCode::CONFLICT, code, Some(field.into()), message)
    }

    /// `400 invalid` for a field whose value the rules accept but the store does not.
    pub fn invalid(field: &'static str, message: impl Into<String>) -> laravel::Error {
        Self::error(StatusCode::BAD_REQUEST, "invalid", Some(field), message)
    }

    /// `422 code` for the field at a place in the input, such as `lines.0`.
    pub fn lacking(
        code: &'static str,
        field: impl Into<Cow<'static, str>>,
        message: impl Into<String>,
    ) -> laravel::Error {
        Self::at(
            StatusCode::UNPROCESSABLE_ENTITY,
            code,
            Some(field.into()),
            message,
        )
    }

    /// `401 code` on the attendant API: `no_session`, `not_enrolled`, or why a session ended.
    pub fn unauthorized(code: &'static str, message: impl Into<String>) -> laravel::Error {
        Self::error(StatusCode::UNAUTHORIZED, code, None, message)
    }

    /// `403 code` on the attendant API: `owner_account`, `wrong_shop`.
    pub fn forbidden(code: &'static str, message: impl Into<String>) -> laravel::Error {
        Self::error(StatusCode::FORBIDDEN, code, None, message)
    }

    /// `426 app_outdated`: the phone must update the app before anything else.
    pub fn app_outdated() -> laravel::Error {
        Self::error(
            StatusCode::UPGRADE_REQUIRED,
            "app_outdated",
            None,
            "this app is too old for the shop server; update it",
        )
    }

    pub fn error(
        status: StatusCode,
        code: &'static str,
        field: Option<&'static str>,
        message: impl Into<String>,
    ) -> laravel::Error {
        Self::at(status, code, field.map(Cow::Borrowed), message)
    }

    fn at(
        status: StatusCode,
        code: &'static str,
        field: Option<Cow<'static, str>>,
        message: impl Into<String>,
    ) -> laravel::Error {
        laravel::Error::new(
            status,
            Self {
                code,
                field,
                message: message.into(),
            },
        )
    }
}

/// A throttle's `429` as a refusal, so that it goes back to the form with its code like any other.
pub fn throttled_as_refusal(error: laravel::Error) -> laravel::Error {
    if error.status() != StatusCode::TOO_MANY_REQUESTS {
        return error;
    }
    Refusal::error(
        StatusCode::TOO_MANY_REQUESTS,
        "rate_limited",
        None,
        "too many attempts",
    )
}
