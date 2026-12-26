//! The photos taken of what a customer left, for the owner (021 US5).

use std::collections::HashMap;

use laravel::str::Uuid;
use serde::Serialize;

use super::SaleResource;
use crate::models::{NoPhoto, Sale, ServicePhoto, ServicePhotoState};
use crate::services::service_photos::{self, Listed};

#[derive(Clone, Debug, Serialize)]
pub struct ServicePhotoResource {
    pub id: Uuid,
    /// The fingerprint of its file.
    pub sha256: String,
    /// The single item that it shows, from 1.
    pub piece: i64,
    pub taken_ms: i64,
    /// As that of its sale, or of the change that it came with.
    pub time_certain: bool,
    pub state: ServicePhotoState,
    pub erased_ms: Option<i64>,
    /// It came with a change after the sale.
    pub with_change: bool,
}

impl From<Listed> for ServicePhotoResource {
    fn from(listed: Listed) -> Self {
        let photo = listed.photo;
        Self {
            id: photo.id,
            sha256: photo.sha256,
            piece: photo.piece,
            taken_ms: photo.taken_ms,
            time_certain: listed.time_certain,
            state: listed.state,
            erased_ms: listed.erased_ms,
            with_change: photo.change_id.is_some(),
        }
    }
}

/// Why photos are missing, while one of the `quantity` single items still has none.
pub(super) fn why_none(
    no_photo: Option<NoPhoto>,
    photos: &[ServicePhotoResource],
    quantity: i64,
) -> Option<NoPhoto> {
    no_photo.filter(|_| (1..=quantity).any(|piece| photos.iter().all(|p| p.piece != piece)))
}

/// The photos of some sales, each under the line, or the part of a package, that it shows.
pub(super) struct PhotosBySold(HashMap<Uuid, Vec<ServicePhotoResource>>);

impl PhotosBySold {
    pub(super) async fn of(sales: &[Sale]) -> laravel::Result<Self> {
        let mut by_sold: HashMap<Uuid, Vec<ServicePhotoResource>> = HashMap::new();
        for listed in service_photos::listed(sales).await? {
            let photo = &listed.photo;
            let sold = photo.sale_part_id.unwrap_or(photo.sale_line_id);
            by_sold.entry(sold).or_default().push(listed.into());
        }
        Ok(Self(by_sold))
    }

    /// Those of a line or part, by single item and in the order taken.
    pub(super) fn take(&mut self, sold: Uuid) -> Vec<ServicePhotoResource> {
        self.0.remove(&sold).unwrap_or_default()
    }
}

impl SaleResource {
    /// Reads the files of its photos, so that one changed after it arrived says so (AS5-2).
    pub(super) async fn check_photos(&mut self) -> laravel::Result<()> {
        let photos = ServicePhoto::of_sales([self.id]).await?.into_iter();
        let photos: HashMap<Uuid, ServicePhoto> = photos.map(|p| (p.id, p)).collect();
        let mut shown: Vec<&mut ServicePhotoResource> = Vec::new();
        for line in &mut self.lines {
            shown.extend(&mut line.photos);
            shown.extend(line.parts.iter_mut().flat_map(|part| &mut part.photos));
        }
        shown.extend(
            self.photo_changes
                .iter_mut()
                .map(|change| &mut change.photo),
        );
        shown.retain(|photo| photo.state == ServicePhotoState::Here);
        for shown in shown {
            if let Some(photo) = photos.get(&shown.id) {
                let read = service_photos::large(photo).await?;
                shown.state = read.map_or(ServicePhotoState::Missing, |(_, state)| state);
            }
        }
        Ok(())
    }
}
