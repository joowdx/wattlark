use laravel::http::UploadedFile;

/// Whether the file is a photo of the sale is not a matter of its shape: any other one is
/// `photo_differs`.
#[laravel::input]
#[validate(anyone)]
pub struct StoreServicePhoto {
    /// The key of the sale's record.
    #[validate(required, max_length(64))]
    pub key: String,
    #[validate(required)]
    pub photo: UploadedFile,
}
