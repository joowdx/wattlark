use laravel::hash::Password;

#[laravel::input]
#[validate(anyone)]
pub struct StoreSession {
    #[validate(required)]
    pub login: String,
    #[validate(required)]
    pub password: Password,
}
