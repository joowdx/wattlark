//! Enrolling shop phones (010 attendant-api.md `POST /enrolments`, owner "Devices" screen).

#[laravel::input]
#[validate(anyone)]
pub struct StoreEnrolment {
    #[validate(required, max_length(20))]
    pub code: String,
    pub app_version: Option<i64>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreEnrolmentCode {
    #[validate(required, max_length(40), label = "device name")]
    pub phone_name: String,
}
