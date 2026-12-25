//! `POST /shops/{shop}/photos`: makes the owner's file as light as a photo from a tablet, for a
//! sale at the Counter (021 research R9). Nothing is kept: the page sends it again with the sale.

use laravel::http::{Response, UploadedFile};
use laravel::prelude::*;
use laravel::validation::InvalidInput;

use super::jpeg;
use crate::models::{Shop, User};
use crate::support::pictures::photo;

#[laravel::input]
#[validate(authenticated)]
pub struct StoreSmallerPhoto {
    #[validate(required)]
    pub photo: UploadedFile,
}

pub async fn store(
    _: Authenticated<User>,
    _: Shop,
    Valid(input): Valid<StoreSmallerPhoto>,
) -> laravel::Result<Response> {
    let photo = photo::light(input.photo.bytes().await?).await;
    let photo = photo.map_err(|refusal| {
        let mut errors = InvalidInput::new();
        errors.add("photo", refusal.to_string());
        errors
    })?;
    Ok(jpeg(photo.into()))
}
