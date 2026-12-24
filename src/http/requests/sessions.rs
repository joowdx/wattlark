use laravel::hash::Password;
use laravel::str::Uuid;

#[laravel::input]
#[validate(anyone)]
pub struct StoreSession {
    #[validate(required)]
    pub username: String,
    #[validate(required)]
    pub password: Password,
}

#[laravel::input]
#[validate(anyone)]
pub struct ResumeSession {
    #[validate(required)]
    pub sign_in_id: Uuid,
    #[validate(required)]
    pub sign_in_key: String,
}
