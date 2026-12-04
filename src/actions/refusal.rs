use laravel::http::StatusCode;

/// A use case refused for a reason the caller can fix (001 http-api.md Conventions): a taken
/// name, a plug assigned elsewhere. The API shows `code`; a form shows `message` under `field`.
#[derive(Debug, thiserror::Error)]
#[error("{message}")]
pub struct Refusal {
    pub code: &'static str,
    pub field: Option<&'static str>,
    pub message: String,
}

impl Refusal {
    /// `409 code`, shown under `field` on a form.
    pub fn conflict(
        code: &'static str,
        field: &'static str,
        message: impl Into<String>,
    ) -> laravel::Error {
        Self::error(StatusCode::CONFLICT, code, Some(field), message)
    }

    /// `400 invalid` for a field whose value the rules accept but the store does not.
    pub fn invalid(field: &'static str, message: impl Into<String>) -> laravel::Error {
        Self::error(StatusCode::BAD_REQUEST, "invalid", Some(field), message)
    }

    pub fn error(
        status: StatusCode,
        code: &'static str,
        field: Option<&'static str>,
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
