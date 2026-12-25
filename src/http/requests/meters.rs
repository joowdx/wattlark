use crate::actions::Refusal;
use crate::actions::meter_registrations::NewMeter;
use crate::support::mac::MacError;
use laravel::str::Uuid;

#[laravel::input]
#[validate(authenticated)]
pub struct StoreMeter {
    #[validate(required, mac_address)]
    pub mac: String,
    #[validate(required)]
    pub driver: String,
    pub account_id: Uuid,
    #[validate(ipv4)]
    pub ip: Option<String>,
    pub machine_id: Option<Uuid>,
}

/// `mac_address` accepts spellings the stored form does not; those are refused under `mac`.
impl TryFrom<StoreMeter> for NewMeter {
    type Error = laravel::Error;

    fn try_from(input: StoreMeter) -> laravel::Result<Self> {
        Ok(Self {
            mac: input
                .mac
                .parse()
                .map_err(|e: MacError| Refusal::invalid("mac", e.0))?,
            driver: input.driver,
            account_id: input.account_id,
            ip: input.ip,
            machine_id: input.machine_id,
        })
    }
}
