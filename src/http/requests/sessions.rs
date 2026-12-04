use laravel::hash::Password;

#[laravel::input]
#[validate(anyone)]
pub struct StoreSession {
    #[validate(required)]
    pub username: String,
    #[validate(required)]
    pub password: Password,
}
