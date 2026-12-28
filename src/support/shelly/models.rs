//! The models that can be read (022 research R15), and what a Shelly says it is.

use serde_json::Value;

use super::MAKER;
use crate::services::DriverError;
use crate::services::meter_driver::{MeterKind, MeterModel, SignIn};
use crate::services::meter_finder::{What, own_name};
use crate::support::Mac;

const fn model(
    name: &'static str,
    codes: &'static [&'static str],
    kind: MeterKind,
    switch: bool,
    channels: u8,
) -> MeterModel {
    MeterModel {
        name,
        codes,
        kind,
        sign_in: SignIn::OwnPassword,
        switch,
        channels,
        tried: false,
    }
}

const fn wired(
    name: &'static str,
    codes: &'static [&'static str],
    switch: bool,
    channels: u8,
) -> MeterModel {
    model(name, codes, MeterKind::Wired, switch, channels)
}

const fn plug(name: &'static str, codes: &'static [&'static str]) -> MeterModel {
    model(name, codes, MeterKind::Plug, true, 1)
}

const fn clamp(name: &'static str, codes: &'static [&'static str], channels: u8) -> MeterModel {
    model(name, codes, MeterKind::Clamp, false, channels)
}

/// Somebody read a real one with this server (022 FR-019).
const fn tried(model: MeterModel) -> MeterModel {
    MeterModel {
        tried: true,
        ..model
    }
}

/// Several codes are one model in several makes: another revision, country or size of clamp.
pub(super) static MODELS: [MeterModel; 22] = [
    tried(wired(
        "Plus 1PM",
        &["SNSW-001P16EU", "SNSW-001P15UL"],
        true,
        1,
    )),
    wired("Plus 1PM Mini", &["SNSW-001P8EU"], true, 1),
    wired(
        "Pro 1PM",
        &[
            "SPSW-001PE16EU",
            "SPSW-101PE16EU",
            "SPSW-201PE16EU",
            "SPSW-201PE15UL",
        ],
        true,
        1,
    ),
    wired("1PM Gen3", &["S3SW-001P16EU"], true, 1),
    wired("1PM Mini Gen3", &["S3SW-001P8EU"], true, 1),
    wired("1PM Gen4", &["S4SW-001P16EU"], true, 1),
    wired("1PM Mini Gen4", &["S4SW-001P8EU"], true, 1),
    wired("Plus PM Mini", &["SNPM-001PCEU16"], false, 1),
    plug("Plus Plug S", &["SNPL-00112EU", "SNPL-10112EU"]),
    plug("Plus Plug IT", &["SNPL-00110IT"]),
    plug("Plus Plug UK", &["SNPL-00112UK"]),
    plug("Plus Plug US", &["SNPL-00116US"]),
    plug("Plug S Gen3", &["S3PL-00112EU"]),
    plug("Plug US Gen4", &["S4PL-00116US"]),
    wired(
        "Plus 2PM",
        &["SNSW-002P16EU", "SNSW-102P16EU", "SNSW-002P15UL"],
        true,
        2,
    ),
    wired(
        "Pro 2PM",
        &["SPSW-002PE16EU", "SPSW-102PE16EU", "SPSW-202PE16EU"],
        true,
        2,
    ),
    wired("2PM Gen3", &["S3SW-002P16EU"], true, 2),
    wired("2PM Gen4", &["S4SW-002P16EU"], true, 2),
    clamp("Pro EM", &["SPEM-002CEBEU50"], 2),
    clamp("EM Gen3", &["S3EM-002CXCEU"], 2),
    clamp(
        "Pro 3EM",
        &[
            "SPEM-003CEBEU",
            "SPEM-003CEBEU120",
            "SPEM-003CEBEU63",
            "SPEM-003CEBEU400",
        ],
        3,
    ),
    clamp("3EM Gen3", &["S3EM-003CXCEU63"], 3),
];

/// What a Shelly tells anybody who asks, before a sign-in.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct About {
    pub mac: Mac,
    /// Its code, or its type when it is of the first generation.
    pub model: String,
    pub first_generation: bool,
    pub name: Option<String>,
    pub asks_password: Option<bool>,
}

impl About {
    pub fn parse(answer: &Value) -> Result<Self, DriverError> {
        let first_generation = answer["gen"].is_null();
        let (model, asks) = if first_generation {
            ("type", "auth")
        } else {
            ("model", "auth_en")
        };
        let told = |field: &str| {
            let missing = || DriverError::Protocol(format!("missing field `{field}`"));
            answer[field]
                .as_str()
                .and_then(own_name)
                .ok_or_else(missing)
        };
        let mac = told("mac")?.parse();
        Ok(Self {
            mac: mac.map_err(|_| DriverError::Protocol("not a MAC address".into()))?,
            model: told(model)?,
            first_generation,
            name: answer["name"].as_str().and_then(own_name),
            asks_password: answer[asks].as_bool(),
        })
    }

    pub fn what(&self) -> What {
        let mut models = MODELS.iter();
        match models.find(|m| !self.first_generation && m.is(&self.model)) {
            Some(model) => What::Supported(model),
            None => What::Unsupported(format!("{MAKER} {}", self.model)),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use serde_json::json;

    use super::*;

    #[test]
    fn no_code_belongs_to_two_models() {
        let codes: Vec<_> = MODELS.iter().flat_map(|m| m.codes).collect();
        assert_eq!(codes.iter().collect::<BTreeSet<_>>().len(), codes.len());
    }

    #[test]
    fn fr_019_only_a_model_somebody_read_a_real_one_of_is_tried() {
        let tried: Vec<_> = MODELS.iter().filter(|m| m.tried).map(|m| m.name).collect();
        assert_eq!(tried, ["Plus 1PM"]);
    }

    #[test]
    fn a_clamp_has_no_switch_and_every_model_its_own_password() {
        for m in &MODELS {
            assert!(m.kind != MeterKind::Clamp || !m.switch, "{}", m.name);
            assert_eq!(m.sign_in, SignIn::OwnPassword, "{}", m.name);
        }
    }

    #[test]
    fn a_first_generation_one_is_told_by_its_type() {
        let answer = json!({"type": "SHSW-1", "mac": "AABBCC000101", "auth": false});
        let about = About::parse(&answer).unwrap();
        assert_eq!(about.what(), What::Unsupported("Shelly SHSW-1".into()));
        assert_eq!(about.asks_password, Some(false));
    }

    #[test]
    fn an_answer_without_a_mac_address_or_model_is_no_shelly() {
        for answer in [
            json!(null),
            json!([]),
            json!({"hello": "world"}),
            json!({"gen": 2, "model": "SNSW-001P16EU"}),
            json!({"gen": 2, "model": "SNSW-001P16EU", "mac": "nonsense"}),
            json!({"gen": 2, "mac": "AABBCC000101"}),
        ] {
            assert!(About::parse(&answer).is_err(), "{answer}");
        }
    }
}
