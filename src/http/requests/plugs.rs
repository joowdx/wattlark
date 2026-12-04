use crate::actions::Refusal;
use crate::actions::plug_registrations::NewPlug;
use crate::support::mac::MacError;

#[laravel::input]
#[validate(authenticated)]
pub struct StorePlug {
    #[validate(required, mac_address)]
    pub mac: String,
    #[validate(required)]
    pub driver: String,
    pub account_id: i64,
    #[validate(ipv4)]
    pub ip: Option<String>,
    pub machine_id: Option<i64>,
}

/// `mac_address` accepts spellings the stored form does not; those are refused under `mac`.
impl TryFrom<StorePlug> for NewPlug {
    type Error = laravel::Error;

    fn try_from(input: StorePlug) -> laravel::Result<Self> {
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
