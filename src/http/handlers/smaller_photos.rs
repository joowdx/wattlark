//! `POST /shops/{shop}/photos`: makes the owner's file as light as a photo from a tablet, for a
//! sale at the Counter (021 research R9). It is kept as a draft, which the sale names by its fingerprint.

use laravel::http::{Response, UploadedFile};
use laravel::prelude::*;
use laravel::storage::Bytes;
use laravel::validation::InvalidInput;

use super::jpeg;
use crate::models::{Shop, User};
use crate::services::photo_drafts;
use crate::support::pictures::photo;

#[laravel::input]
#[validate(authenticated)]
pub struct StoreSmallerPhoto {
    #[validate(required)]
    pub photo: UploadedFile,
}

pub async fn store(
    _: Authenticated<User>,
    shop: Shop,
    Valid(input): Valid<StoreSmallerPhoto>,
) -> laravel::Result<Response> {
    let photo = photo::light(input.photo.bytes().await?).await;
    let photo = photo.map_err(|refusal| {
        let mut errors = InvalidInput::new();
        errors.add("photo", refusal.to_string());
        errors
    })?;
    let photo = Bytes::from(photo);
    let sha256 = photo_drafts::keep(shop.id, photo.clone()).await?;
    Ok(jpeg(photo).with_header("etag", format!("\"{sha256}\"")))
}
