#[laravel::input]
#[validate(authenticated)]
pub struct UpdateReceivedPayment {
    #[validate(required)]
    pub received: bool,
}
