use crate::actions::shops::NewShop;

#[laravel::input]
#[validate(authenticated)]
pub struct StoreShop {
    #[validate(required, max_length(100))]
    pub name: String,
    #[validate(required, timezone)]
    pub time_zone: String,
}

impl From<StoreShop> for NewShop {
    fn from(input: StoreShop) -> Self {
        Self {
            name: input.name,
            time_zone: input.time_zone,
        }
    }
}
