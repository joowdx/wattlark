use laravel::http::UploadedFile;

#[laravel::input]
#[validate(anyone)]
pub struct StoreReceiptPhoto {
    /// The key of the sale's record.
    #[validate(required, max_length(64))]
    pub key: String,
    #[validate(required, mimes("jpg"), max_kilobytes(1024))]
    pub photo: UploadedFile,
    /// The lines the app read from it.
    pub text: Option<String>,
}
