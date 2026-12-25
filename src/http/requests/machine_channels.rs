use laravel::str::Uuid;
/// `{channel_id}` fits that meter and `{channel_id: null}` takes the machine's meter off; with `move`
/// a meter held by another machine is taken off there first (the screen confirms that).
#[laravel::input]
#[validate(authenticated)]
pub struct UpdateMachineChannel {
    #[validate(present)]
    pub channel_id: Option<Uuid>,
    #[serde(rename = "move", default)]
    pub move_it: bool,
}
