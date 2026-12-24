use laravel::model::model;
use laravel::str::Uuid;

/// The customer's name that came with a held record, kept apart from it until the owner decides.
#[model]
pub struct HeldName {
    #[key]
    pub record_id: Uuid,
    pub shop_id: Uuid,
    pub name: String,
}
