//! The photos of what customers left, for the app (021 contracts/attendant-api.md).

use laravel::str::Uuid;
use serde::Serialize;

use super::ServicePhotoResource;
use crate::models::ServicePhotoState;

#[derive(Debug, Serialize)]
pub struct AppPhoto {
    pub id: Uuid,
    /// The single item that it shows, from 1.
    pub piece: i64,
    /// By it the tablet that took the photo finds its own copy.
    pub sha256: String,
    pub state: AppPhotoState,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum AppPhotoState {
    Waiting,
    Here,
    /// It cannot be shown any more, or never could. Why is for the owner.
    Missing,
    Erased,
}

impl From<ServicePhotoResource> for AppPhoto {
    fn from(photo: ServicePhotoResource) -> Self {
        Self {
            id: photo.id,
            piece: photo.piece,
            sha256: photo.sha256,
            state: photo.state.into(),
        }
    }
}

impl From<ServicePhotoState> for AppPhotoState {
    fn from(state: ServicePhotoState) -> Self {
        match state {
            ServicePhotoState::Waiting => Self::Waiting,
            ServicePhotoState::Here => Self::Here,
            ServicePhotoState::Never | ServicePhotoState::Changed | ServicePhotoState::Missing => {
                Self::Missing
            }
            ServicePhotoState::Erased => Self::Erased,
        }
    }
}
