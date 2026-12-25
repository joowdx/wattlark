use laravel::str::Uuid;
/// `{device_id}` fits that meter and `{device_id: null}` takes the machine's meter off; with `move`
/// a meter held by another machine is taken off there first (the screen confirms that).
#[laravel::input]
#[validate(authenticated)]
pub struct UpdateMachineChannel {
    #[validate(present)]
    pub device_id: Option<Uuid>,
    #[serde(rename = "move", default)]
    pub move_it: bool,
}
