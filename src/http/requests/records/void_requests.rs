use super::NamedInput;
use crate::actions::phone_records::Work;

#[laravel::input]
#[validate(anyone)]
pub(super) struct VoidRequestData {
    sale: NamedInput,
    #[validate(
        required.message("Say why this sale should be voided."),
        regex(r"\S").message("Say why this sale should be voided."),
        max_length(200).message("Keep the reason to 200 characters.")
    )]
    reason: String,
}

impl VoidRequestData {
    pub(super) fn work(self) -> laravel::Result<Work> {
        Ok(Work::VoidRequest {
            sale: self.sale.reference()?,
            reason: self.reason,
        })
    }
}
