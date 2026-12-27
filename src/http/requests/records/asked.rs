//! What a tablet says it asked for with something it sold, and the photos taken for it.

use laravel::str::Uuid;

use crate::actions::sale_photos::{self, Taken};
use crate::models::{AskedFor, Asks, NoPhoto};

/// A photo taken for a line or a part. Its file comes later, on its own.
#[laravel::input]
pub(super) struct TakenInput {
    /// The single item; the sale knows how many there are.
    #[validate(required, min_value(1))]
    piece: i64,
    #[validate(required, regex(r"\A[0-9a-f]{64}\z"))]
    sha256: String,
    #[validate(required, min_value(0), max_value(86_400_000))]
    before_ms: i64,
}

/// What the tablet asked for when it sold; what it does not say it did not ask (021 FR-020).
pub(super) fn asked(
    photo: Option<Asks>,
    name: Option<Asks>,
    tracked: Option<bool>,
    queue: Option<Uuid>,
) -> AskedFor {
    let tracked = tracked.unwrap_or(false);
    AskedFor {
        photo: photo.unwrap_or(Asks::No),
        name: name.unwrap_or(Asks::No),
        tracked,
        queue: queue.filter(|_| tracked),
    }
}

pub(super) fn taken(photos: Option<Vec<TakenInput>>, no_photo: Option<NoPhoto>) -> Taken {
    let photos = photos.into_iter().flatten();
    let photos = photos.map(|photo| sale_photos::NewPhoto {
        piece: photo.piece,
        sha256: photo.sha256,
        before_ms: photo.before_ms,
    });
    Taken {
        photos: photos.collect(),
        no_photo,
    }
}
