//! The file of the app on offer, open like its description (031 contracts/attendant-api.md).

use laravel::http::File;
use laravel::prelude::*;

use crate::services::OfferedApp;

/// Another version is a `404`: a device takes only what it was just offered.
pub async fn show(
    Params(version): Params<String>,
    app: Inject<OfferedApp>,
) -> laravel::Result<File> {
    let package = app.version(&version).or_abort(404)?;
    Ok(File::new(&package.path).content_type("application/vnd.android.package-archive"))
}
