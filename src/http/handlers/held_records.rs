//! `GET /shops/{shop}/held-records`: what the shop's tablets sent that needs the owner's word
//! (013 AS6-4).

use laravel::inertia::{self, Page, props};

use crate::http::resources::HeldRecordRow;
use crate::models::Shop;

pub async fn index(shop: Shop) -> laravel::Result<Page> {
    let (open, decided) = HeldRecordRow::for_shop(&shop).await?;
    Ok(inertia::render("HeldRecords", props! { open, decided }))
}
