//! The files of the photos services ask for, each in two sizes (021 research R5, R7).

use std::collections::{HashMap, HashSet};

use laravel::model::{create, update};
use laravel::storage::{self, Bytes, Disk, NotFound};
use laravel::str::Uuid;
use laravel::stream::TryStreamExt;
use tokio::sync::RwLock;

use crate::models::{
    Phone, Sale, ServicePhoto, ServicePhotoChange, ServicePhotoFile, ServicePhotoState,
};
use crate::services::queue_news;
use crate::support::{sha256_hex, transaction};

/// Held to write files, and alone to remove a folder: a photo that arrives then would go with it.
static FOLDERS: RwLock<()> = RwLock::const_new(());

pub(super) fn disk() -> laravel::Result<Disk> {
    storage::disk("service-photos")
}

/// Stores the two sizes of one picture for each of `photos`: the files first, so that a row always had
/// them. False when all were here already, also when they arrive twice at once.
pub async fn keep(
    photos: &[ServicePhoto],
    large: Bytes,
    small: Bytes,
    now_ms: i64,
) -> laravel::Result<bool> {
    let new = without_file(photos).await?;
    let mut kept = write(&new, &large, &small).await;
    if kept.is_ok() {
        let sizes = (large.len() as i64, small.len() as i64);
        kept = transaction::write(async || save(&new, sizes, now_ms).await).await;
    }
    if kept.is_err() {
        // Another delivery of the same picture may have come first; its files stay.
        for photo in without_file(&new).await? {
            disk()?.delete(&photo.path()).await?;
            disk()?.delete(&photo.small_path()).await?;
        }
    }
    kept.map(|()| !new.is_empty())
}

async fn without_file(photos: &[ServicePhoto]) -> laravel::Result<Vec<ServicePhoto>> {
    let ids = photos.iter().map(|photo| photo.id);
    let files = ServicePhotoFile::query().filter(ServicePhotoFile::photo_id.is_in(ids));
    let here: HashSet<Uuid> = files.get().await?.iter().map(|f| f.photo_id).collect();
    let missing = photos.iter().filter(|photo| !here.contains(&photo.id));
    Ok(missing.cloned().collect())
}

async fn write(photos: &[ServicePhoto], large: &Bytes, small: &Bytes) -> laravel::Result<()> {
    let _writing = FOLDERS.read().await;
    for photo in photos {
        disk()?.put(&photo.path(), large.clone()).await?;
        disk()?.put(&photo.small_path(), small.clone()).await?;
    }
    Ok(())
}

async fn save(
    photos: &[ServicePhoto],
    (bytes, small_bytes): (i64, i64),
    now_ms: i64,
) -> laravel::Result<()> {
    for photo in without_file(photos).await? {
        create!(ServicePhotoFile {
            photo_id: photo.id,
            shop_id: photo.shop_id,
            bytes: bytes,
            small_bytes: small_bytes,
            arrived_ms: now_ms,
        })
        .await?;
        queue_news::after_save_of_sale(photo.sale_id).await?;
    }
    Ok(())
}

/// A photo with what became of its file, as far as lists say it.
pub struct Listed {
    pub photo: ServicePhoto,
    pub state: ServicePhotoState,
    pub erased_ms: Option<i64>,
    /// Whether the time of its sale, or of the change that it came with, is sure.
    pub time_certain: bool,
}

/// The photos of `sales` that stand, in the order taken. The files are looked for but not read: only [`large`]
/// finds one that was changed.
pub async fn listed(sales: &[Sale]) -> laravel::Result<Vec<Listed>> {
    with_states(
        ServicePhoto::standing_of(sales.iter().map(|sale| sale.id)).await?,
        sales,
    )
    .await
}

/// `photos`, of `sales`, as [`listed`] gives them.
pub async fn with_states(
    photos: Vec<ServicePhoto>,
    sales: &[Sale],
) -> laravel::Result<Vec<Listed>> {
    if photos.is_empty() {
        return Ok(Vec::new());
    }
    let files = ServicePhotoFile::query()
        .filter(ServicePhotoFile::photo_id.is_in(photos.iter().map(|photo| photo.id)));
    let files = files.get().await?.into_iter().map(|f| (f.photo_id, f));
    let files: HashMap<Uuid, ServicePhotoFile> = files.collect();
    let changes = photos.iter().filter_map(|photo| photo.change_id);
    let changes = ServicePhotoChange::query().filter(ServicePhotoChange::id.is_in(changes));
    let changes = changes
        .get()
        .await?
        .into_iter()
        .map(|c| (c.id, (c.phone_id, c.time_certain)));
    // What a photo came with, a sale or a change: the tablet that has it, and whether its time is sure.
    let mut came_with: HashMap<Uuid, (Option<Uuid>, bool)> = changes.collect();
    came_with.extend(sales.iter().map(|s| (s.id, (s.phone_id, s.time_certain))));
    let revoked = Phone::revoked(came_with.values().filter_map(|(phone, _)| *phone)).await?;

    let mut listed = Vec::with_capacity(photos.len());
    for photo in photos {
        let file = files.get(&photo.id);
        let came_with = came_with.get(&photo.change_id.unwrap_or(photo.sale_id));
        let (phone, time_certain) = came_with.copied().unwrap_or_default();
        let on_tablet = phone.is_some_and(|id| !revoked.contains(&id));
        let found = file.is_some() && disk()?.exists(&photo.path()).await?;
        listed.push(Listed {
            state: state(file, found, on_tablet),
            erased_ms: file.and_then(|file| file.erased_ms),
            time_certain,
            photo,
        });
    }
    Ok(listed)
}

/// `found`: the file is on the disk. `on_tablet`: the tablet that took it can still send it.
fn state(file: Option<&ServicePhotoFile>, found: bool, on_tablet: bool) -> ServicePhotoState {
    match file {
        None if on_tablet => ServicePhotoState::Waiting,
        None => ServicePhotoState::Never,
        Some(file) if file.erased_ms.is_some() => ServicePhotoState::Erased,
        Some(_) if found => ServicePhotoState::Here,
        Some(_) => ServicePhotoState::Missing,
    }
}

/// The large picture, with whether it is still the one taken for the sale; None without a file.
pub async fn large(photo: &ServicePhoto) -> laravel::Result<Option<(Bytes, ServicePhotoState)>> {
    let picture = read(&photo.path()).await?;
    Ok(picture.map(|picture| {
        let same = sha256_hex(&picture) == photo.sha256;
        let state = match same {
            true => ServicePhotoState::Here,
            false => ServicePhotoState::Changed,
        };
        (picture, state)
    }))
}

/// The small picture; None without a file.
pub async fn small(photo: &ServicePhoto) -> laravel::Result<Option<Bytes>> {
    read(&photo.small_path()).await
}

pub(super) async fn read(path: &str) -> laravel::Result<Option<Bytes>> {
    match disk()?.get(path).await {
        Ok(picture) => Ok(Some(picture)),
        Err(error) if error.is::<NotFound>() => Ok(None),
        Err(error) => Err(error),
    }
}

/// Erases both files of `photo` and notes when.
pub async fn erase(photo: &ServicePhoto, now_ms: i64) -> laravel::Result<()> {
    disk()?.delete(&photo.path()).await?;
    disk()?.delete(&photo.small_path()).await?;
    let row = ServicePhotoFile::query().filter(ServicePhotoFile::photo_id.eq(photo.id));
    update!(row {
        erased_ms: Some(now_ms)
    })
    .await?;
    queue_news::after_save_of_sale(photo.sale_id).await
}

/// Removes the folder of `shop` once it holds no file.
pub async fn leave_no_empty_folder(shop: Uuid) -> laravel::Result<()> {
    let _alone = FOLDERS.write().await;
    let folder = shop.to_string();
    let files: Vec<String> = disk()?.files(&folder).try_collect().await?;
    if files.is_empty() {
        disk()?.delete_directory(&folder).await?;
    }
    Ok(())
}
