use crate::actions::Refusal;
use crate::actions::first_sign_ins::TypedSignIn;
use crate::actions::meter_channels::Wanted;
use crate::actions::meter_registrations::NewMeter;
use crate::services::Secret;
use crate::support::mac::MacError;
use laravel::str::Uuid;

/// Looks at the whole network, or at one address.
#[laravel::input]
#[validate(authenticated)]
pub struct StoreMeterScan {
    #[serde(default)]
    pub ip: Option<String>,
}

/// All the other networks that a scan searches, as typed.
#[laravel::input]
#[validate(authenticated)]
pub struct UpdateMeterNetworks {
    #[validate(present, max_items(100))]
    pub networks: Vec<String>,
}

/// `account_id`, or `username` and `password`, or `password` alone, as the meter signs in.
#[laravel::input]
#[validate(authenticated)]
pub struct StoreMeter {
    #[validate(required)]
    pub mac: String,
    #[validate(required)]
    pub ip: String,
    #[serde(default)]
    pub account_id: Option<Uuid>,
    #[validate(max_length(254))]
    #[serde(default)]
    pub username: Option<String>,
    #[serde(default)]
    pub password: Option<String>,
    #[serde(default)]
    pub machine_id: Option<Uuid>,
    #[serde(rename = "move", default)]
    pub move_it: bool,
}

impl TryFrom<StoreMeter> for NewMeter {
    type Error = laravel::Error;

    fn try_from(input: StoreMeter) -> laravel::Result<Self> {
        let typed = |text: Option<String>| text.filter(|t| !t.is_empty());
        Ok(Self {
            mac: input
                .mac
                .parse()
                .map_err(|e: MacError| Refusal::invalid("mac", e.0))?,
            ip: input.ip,
            sign_in: TypedSignIn {
                account_id: input.account_id,
                username: typed(input.username),
                password: typed(input.password).map(Secret::new),
            },
            machine_id: input.machine_id,
            move_it: input.move_it,
        })
    }
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateMeterPassword {
    #[validate(required)]
    pub password: String,
}

#[laravel::input]
pub struct WantedChannel {
    pub id: Uuid,
    #[validate(present)]
    pub machine_id: Option<Uuid>,
}

/// Channels left out stay as they are; an empty `machine_id` takes the machine off.
#[laravel::input]
#[validate(authenticated)]
pub struct UpdateMeterChannels {
    #[validate(required)]
    pub channels: Vec<WantedChannel>,
    #[serde(rename = "move", default)]
    pub move_it: bool,
}

impl UpdateMeterChannels {
    pub fn wanted(&self) -> Vec<Wanted> {
        let one = |c: &WantedChannel| Wanted {
            channel_id: c.id,
            machine_id: c.machine_id,
        };
        self.channels.iter().map(one).collect()
    }
}
