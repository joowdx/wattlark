//! The answer of `Shelly.GetStatus`: its parts that measure become channels.

use std::collections::BTreeMap;

use serde_json::{Map, Value};

use crate::services::DriverError;
use crate::services::meter_driver::{ChannelRead, Sample};
use crate::support::Mac;

/// Parts numbered higher belong to add-ons and virtual parts, not to the meter itself.
const PARTS: usize = 16;

/// What goes wrong with the power itself; other errors leave it as it is.
const NO_POWER: [&str; 5] = [
    "power_meter_failure",
    "ct_type_not_set",
    "out_of_range:apower",
    "out_of_range:act_power",
    "out_of_range:active_power",
];

#[derive(Debug, PartialEq)]
pub(super) struct Status {
    pub mac: Mac,
    pub running_s: Option<u64>,
    pub channels: Vec<ChannelRead>,
}

impl Status {
    pub fn parse(answer: &Value) -> Result<Self, DriverError> {
        let parts = answer.as_object().ok_or_else(|| invalid("answer"))?;
        let mac = answer["sys"]["mac"].as_str().and_then(|m| m.parse().ok());
        Ok(Self {
            mac: mac.ok_or_else(|| invalid("sys.mac"))?,
            running_s: answer["sys"]["uptime"].as_u64(),
            channels: channels(parts)?,
        })
    }
}

fn invalid(what: &str) -> DriverError {
    DriverError::Protocol(format!("invalid or missing `{what}`"))
}

fn channels(parts: &Map<String, Value>) -> Result<Vec<ChannelRead>, DriverError> {
    let mut found = BTreeMap::new();
    for (name, part) in parts {
        let Some((kind, id)) = name.split_once(':') else {
            continue;
        };
        let Some(id) = id.parse::<usize>().ok().filter(|id| *id < PARTS) else {
            continue;
        };
        match kind {
            // Without a power it is a plain contact.
            "switch" if part.get("apower").is_some() => {
                let on = part["output"].as_bool().ok_or_else(|| invalid("output"))?;
                found.insert(id + 1, measured(part, "", "apower", Some(on))?);
            }
            "pm1" => {
                found.insert(id + 1, measured(part, "", "apower", None)?);
            }
            "em1" => {
                found.insert(id + 1, measured(part, "", "act_power", None)?);
            }
            "em" if id == 0 => {
                for (number, wire) in (1..).zip(["a_", "b_", "c_"]) {
                    found.insert(number, measured(part, wire, "act_power", None)?);
                }
            }
            _ => {}
        }
    }
    let last = *found.keys().next_back().ok_or(DriverError::NoChannels)?;
    let missing = || ChannelRead::Silent("not in the answer".into());
    Ok((1..=last)
        .map(|number| found.remove(&number).unwrap_or_else(missing))
        .collect())
}

/// One channel of `part`, whose fields begin with `wire`.
fn measured(
    part: &Value,
    wire: &str,
    power: &str,
    relay_on: Option<bool>,
) -> Result<ChannelRead, DriverError> {
    if let Some(error) = no_power(part, wire) {
        return Ok(ChannelRead::Silent(error.into()));
    }
    let Some(power_w) = number(part, &format!("{wire}{power}"))? else {
        return Ok(ChannelRead::Silent("no power".into()));
    };
    let sample = Sample {
        power_w,
        voltage_v: number(part, &format!("{wire}voltage"))?,
        current_a: number(part, &format!("{wire}current"))?,
        relay_on,
    };
    sample.checked().map(ChannelRead::Sample)
}

fn no_power(part: &Value, wire: &str) -> Option<&'static str> {
    let told = |error: &str| {
        ["errors", &format!("{wire}errors")]
            .iter()
            .filter_map(|list| part[*list].as_array())
            .flatten()
            .any(|e| e == error)
    };
    NO_POWER.into_iter().find(|error| told(error))
}

fn number(part: &Value, name: &str) -> Result<Option<f64>, DriverError> {
    match &part[name] {
        Value::Null => Ok(None),
        value => value.as_f64().map(Some).ok_or_else(|| invalid(name)),
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use serde_json::json;

    use super::*;

    const FILES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/shelly");

    type Told = (f64, Option<bool>);

    /// The power and switch of each channel of a file, or why it is silent.
    fn expected(file: &str) -> Vec<Result<Told, &'static str>> {
        match file {
            "plus_1pm" => vec![Ok((951.2, Some(true)))],
            "plus_pm_mini" => vec![Ok((88.4, None))],
            "plus_2pm" => vec![Ok((412.7, Some(true))), Ok((-3.2, Some(true)))],
            "pro_em" => vec![Ok((951.2, None)), Ok((-40.5, None))],
            "pro_3em" => vec![Ok((951.2, None)), Ok((-951.1, None)), Ok((715.4, None))],
            "pro_3em_apart" => vec![Ok((10.5, None)), Ok((20.5, None)), Ok((30.5, None))],
            "plus_1" | "plus_2pm_shutter" => vec![],
            "silent_switch" => vec![Err("no power"), Ok((0.0, Some(false)))],
            "silent_pm1" => vec![Err("power_meter_failure")],
            "silent_pm1_range" => vec![Err("out_of_range:apower")],
            "silent_em1" => vec![Err("ct_type_not_set"), Err("out_of_range:act_power")],
            "silent_em_phase" => vec![
                Ok((951.2, None)),
                Err("out_of_range:active_power"),
                Ok((715.4, None)),
            ],
            "silent_em" => vec![Err("power_meter_failure"); 3],
            "silent_em_clamps" => vec![Err("ct_type_not_set"); 3],
            other => panic!("nothing is expected of {other}"),
        }
    }

    fn told(channel: &ChannelRead) -> Result<Told, &str> {
        match channel {
            ChannelRead::Sample(s) => Ok((s.power_w, s.relay_on)),
            ChannelRead::Silent(why) => Err(why),
        }
    }

    #[test]
    fn every_recorded_answer_becomes_its_channels() {
        let mut seen = 0;
        for entry in fs::read_dir(FILES).unwrap() {
            let path = entry.unwrap().path();
            let file = path.file_stem().unwrap().to_str().unwrap();
            let answers: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
            let Some(answer) = answers.get("status") else {
                continue;
            };
            seen += 1;
            let expected = expected(file);
            if expected.is_empty() {
                let error = Status::parse(answer).unwrap_err();
                assert_eq!(error, DriverError::NoChannels, "{file}");
                continue;
            }
            let status = Status::parse(answer).unwrap();
            assert_eq!(status.running_s, Some(11081), "{file}");
            assert_eq!(
                answers["shelly"]["mac"].as_str().unwrap().parse(),
                Ok(status.mac)
            );
            let got: Vec<_> = status.channels.iter().map(told).collect();
            assert_eq!(got, expected, "{file}");
        }
        assert_eq!(seen, 15);
    }

    fn with(parts: Value) -> Result<Status, DriverError> {
        let mut answer = json!({"sys": {"mac": "AABBCC000101"}});
        let all = answer.as_object_mut().unwrap();
        all.extend(parts.as_object().unwrap().clone());
        Status::parse(&answer)
    }

    #[test]
    fn voltage_and_current_are_told_when_they_are_known() {
        let part = json!({"em1:0": {"act_power": 5, "voltage": 230.5, "current": null}});
        let status = with(part).unwrap();
        assert_eq!(status.running_s, None);
        let ChannelRead::Sample(sample) = &status.channels[0] else {
            panic!("silent");
        };
        assert_eq!((sample.voltage_v, sample.current_a), (Some(230.5), None));
    }

    #[test]
    fn a_channel_keeps_its_number_when_one_before_it_is_missing() {
        let status = with(json!({"pm1:1": {"apower": 5.0}})).unwrap();
        assert!(matches!(status.channels[0], ChannelRead::Silent(_)));
        assert_eq!(told(&status.channels[1]), Ok((5.0, None)));
        let error = with(json!({"pm1:4000000000": {"apower": 5.0}, "pm1:x": {}}));
        assert_eq!(error.unwrap_err(), DriverError::NoChannels);
    }

    #[test]
    fn nonsense_is_never_a_number() {
        for parts in [
            json!({"switch:0": {"apower": "5", "output": true}}),
            json!({"switch:0": {"apower": 5.0, "output": "on"}}),
            json!({"switch:0": {"apower": 5.0}}),
            json!({"pm1:0": {"apower": 5.0, "voltage": -230.0}}),
            json!({"em:0": {"a_act_power": [], "b_act_power": 1.0, "c_act_power": 1.0}}),
            json!({"sys": {"mac": "nonsense"}, "pm1:0": {"apower": 5.0}}),
            json!({"sys": null}),
        ] {
            let error = with(parts.clone()).unwrap_err();
            assert!(matches!(error, DriverError::Protocol(_)), "{parts}");
        }
        assert!(Status::parse(&json!([])).is_err());
    }
}
