use laravel::str::Uuid;
/// `{device_id}` fits that plug and `{device_id: null}` takes the machine's plug off; with `move`
/// a plug held by another machine is taken off there first (the screen confirms that).
#[laravel::input]
#[validate(authenticated)]
pub struct UpdateMachinePlug {
    #[validate(present)]
    pub device_id: Option<Uuid>,
    #[serde(rename = "move", default)]
    pub move_it: bool,
}
