use laravel::str::Uuid;

#[laravel::input]
#[validate(anyone)]
pub struct StoreContact {
    #[validate(min_value(0))]
    pub waiting: i64,
    pub on_screen: bool,
    /// Of the attendant signed in on the tablet, online or not.
    pub sign_in_id: Option<Uuid>,
}
