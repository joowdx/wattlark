//! The payment code of a method (015 US1, US3, US5). What the picture and the content may be is
//! checked where they are read, in one place for both (`actions::payment_codes`).

use laravel::http::UploadedFile;
use laravel::str::Uuid;

use crate::actions::code_trials::Answer;
use crate::actions::payment_codes::NewCode;
use crate::support::Money;

#[laravel::input]
#[validate(authenticated)]
pub struct StoreCodeReading {
    #[validate(required)]
    pub picture: UploadedFile,
    /// The method that is to get the code; none for a new one.
    pub method_id: Option<Uuid>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateMethodCode {
    #[validate(required)]
    pub content: String,
    #[validate(max_length(60))]
    pub full_name: Option<String>,
    /// The owner confirmed that the code belongs to another account.
    pub other_account: Option<bool>,
}

impl UpdateMethodCode {
    pub fn code(&self) -> NewCode {
        NewCode::new(self.content.clone(), self.full_name.as_deref())
    }

    pub fn confirms_other_account(&self) -> bool {
        self.other_account.unwrap_or(false)
    }
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreCodeTrial {
    pub code_id: Uuid,
    pub worked: bool,
}

impl From<StoreCodeTrial> for Answer {
    fn from(input: StoreCodeTrial) -> Self {
        Self {
            code_id: input.code_id,
            worked: input.worked,
        }
    }
}

/// Which of the method's codes is shown, and for which total.
#[laravel::query]
pub struct CodeFilter {
    /// None for the code as the owner gave it.
    pub amount_minor: Option<i64>,
    /// The version on the page that asks; None for the current one.
    pub version: Option<Uuid>,
}

impl CodeFilter {
    pub fn total(&self) -> Option<Money> {
        self.amount_minor.map(Money)
    }
}
