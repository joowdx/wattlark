//! Attendant accounts (003 US2). Username as the owner's (3–64), password at least 10 and typed
//! twice; the password is never kept as old input.

#[laravel::input]
#[validate(authenticated)]
pub struct StoreAttendant {
    #[validate(required, min_length(3), max_length(64))]
    pub username: String,
    #[validate(required, min_length(10), confirmed)]
    pub password: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateAttendant {
    #[validate(required)]
    pub enabled: bool,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateAttendantPassword {
    #[validate(required, min_length(10), confirmed)]
    pub password: String,
}
