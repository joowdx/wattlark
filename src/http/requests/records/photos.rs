//! One change of one photo of a recorded sale (021 contracts/attendant-api.md, kind `photos`).

use super::NamedInput;
use crate::actions::phone_records::Work;
use crate::actions::photo_changes::{AddedPhoto, NewPhotoChange};

#[laravel::input]
#[validate(anyone)]
pub(super) struct PhotosData {
    order: NamedInput,
    #[validate(required, min_value(1))]
    line: i64,
    /// Only for an item in a package.
    #[validate(min_value(1))]
    part: Option<i64>,
    #[validate(required, min_value(1))]
    piece: i64,
    #[validate(regex(r"\A[0-9a-f]{64}\z"))]
    removes: Option<String>,
    adds: Option<AddsInput>,
}

/// The new photo. Its file comes later, on its own.
#[laravel::input]
struct AddsInput {
    #[validate(required, regex(r"\A[0-9a-f]{64}\z"))]
    sha256: String,
    #[validate(required, min_value(0), max_value(86_400_000))]
    before_ms: i64,
}

impl PhotosData {
    pub(super) fn work(self, key: &str) -> laravel::Result<Work> {
        Ok(Work::Photos {
            order: self.order.reference()?,
            change: NewPhotoChange {
                submit_key: key.to_owned(),
                line: self.line,
                part: self.part,
                piece: self.piece,
                removes: self.removes,
                adds: self.adds.map(|photo| AddedPhoto {
                    sha256: photo.sha256,
                    before_ms: photo.before_ms,
                }),
            },
        })
    }
}
