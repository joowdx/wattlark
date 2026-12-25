use std::collections::HashMap;

use laravel::db;
use laravel::model::model;
use laravel::str::Uuid;
use serde::Deserialize;
use serde_json::{Map, Value};
use sha2::{Digest, Sha256};

use crate::models::{Machine, MachineKind};
use crate::support::sha256_hex;

/// The profiles compiled into the server (contracts/profile-schema.md). A shipped file never
/// changes; a new number set is a new version file.
pub const SHIPPED: [&str; 6] = [
    include_str!("../../database/profiles/lg-front-loader.v1.json"),
    include_str!("../../database/profiles/lg-front-loader.v2.json"),
    include_str!("../../database/profiles/bench-dryer.v1.json"),
    include_str!("../../database/profiles/general-washer.v1.json"),
    include_str!("../../database/profiles/general-washer.v2.json"),
    include_str!("../../database/profiles/general-dryer.v1.json"),
];

/// One immutable profile version. The detector reads only its params.
#[model]
pub struct ApplianceProfile {
    pub id: Uuid,
    pub key: String,
    pub version: i64,
    pub kind: MachineKind,
    pub name: String,
    pub validated: bool,
    #[serde(skip)]
    pub params: String,
    #[serde(skip)]
    pub params_sha256: String,
    pub created_ms: i64,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WasherParams {
    pub standby_w: f64,
    pub abandon_quiet_ms: i64,
    pub motor_w: f64,
    pub spin_w: f64,
    pub stroke_join_ms: i64,
    pub bump_max_ms: i64,
    pub spin_min_ms: i64,
    pub sensing_bumps: u32,
    pub start_bumps: u32,
    /// Only version 1 files carry it; the detector no longer reads it.
    #[serde(default)]
    pub settle_bumps: u32,
    pub close_quiet_ms: i64,
    pub clear_split_ms: i64,
    /// The least standby before a new cycle's start; 0 (version 1) allows none.
    #[serde(default)]
    pub split_quiet_ms: i64,
    /// Tumbles a cycle's ending may hold after its final spin; 0 (version 1) allows none.
    #[serde(default)]
    pub end_tumbles: u32,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DryerParams {
    pub standby_w: f64,
    pub abandon_quiet_ms: i64,
    pub run_w: f64,
    pub off_w: f64,
    pub off_confirm_ms: i64,
    pub run_min_readings: u32,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ProfileParams {
    Washer(WasherParams),
    Dryer(DryerParams),
}

impl ProfileParams {
    pub fn standby_w(&self) -> f64 {
        match self {
            Self::Washer(p) => p.standby_w,
            Self::Dryer(p) => p.standby_w,
        }
    }

    pub fn abandon_quiet_ms(&self) -> i64 {
        match self {
            Self::Washer(p) => p.abandon_quiet_ms,
            Self::Dryer(p) => p.abandon_quiet_ms,
        }
    }
}

/// A profile file, parsed strictly: an unknown or missing field is an error.
#[derive(Clone, Debug)]
pub struct ProfileFile {
    pub key: String,
    pub version: i64,
    pub kind: MachineKind,
    pub name: String,
    pub validated: bool,
    pub params: ProfileParams,
    /// The params as stored: the file's object without its identity fields, keys sorted.
    pub params_json: String,
}

impl ProfileFile {
    pub fn parse(json: &str) -> laravel::Result<Self> {
        let mut map: Map<String, Value> = serde_json::from_str(json).map_err(bad)?;
        let mut take = |field: &str| {
            map.remove(field)
                .ok_or_else(|| laravel::Error::msg(format!("profile is missing `{field}`")))
        };
        let key: String = serde_json::from_value(take("key")?).map_err(bad)?;
        let version: i64 = serde_json::from_value(take("version")?).map_err(bad)?;
        let kind: MachineKind = serde_json::from_value(take("kind")?).map_err(bad)?;
        let name: String = serde_json::from_value(take("name")?).map_err(bad)?;
        let validated: bool = serde_json::from_value(take("validated")?).map_err(bad)?;
        let params_json = serde_json::to_string(&map).map_err(bad)?;
        let params = ProfileParams::parse(kind, &params_json)
            .map_err(|e| laravel::Error::msg(format!("profile {key} v{version}: {e}")))?;
        Ok(Self {
            key,
            version,
            kind,
            name,
            validated,
            params,
            params_json,
        })
    }
}

impl ProfileParams {
    pub fn parse(kind: MachineKind, params_json: &str) -> laravel::Result<Self> {
        Ok(match kind {
            MachineKind::Washer => {
                let p: WasherParams = serde_json::from_str(params_json).map_err(bad)?;
                if p.sensing_bumps == 0 || p.settle_bumps >= p.start_bumps {
                    return Err(laravel::Error::msg(
                        "washer profile needs sensing_bumps >= 1 and settle_bumps < start_bumps",
                    ));
                }
                Self::Washer(p)
            }
            MachineKind::Dryer => Self::Dryer(serde_json::from_str(params_json).map_err(bad)?),
        })
    }
}

impl ApplianceProfile {
    /// Shipped versions have fixed ids, so seeds and factories can name one without a lookup.
    pub fn shipped_id(key: &str, version: i64) -> Uuid {
        let digest = Sha256::digest(format!("appliance-profile:{key}:v{version}"));
        let mut b = [0u8; 16];
        b.copy_from_slice(&digest[..16]);
        b[6] = (b[6] & 0x0f) | 0x80;
        b[8] = (b[8] & 0x3f) | 0x80;
        Uuid::from_bytes(b)
    }

    /// Inserts shipped versions the database lacks. A stored version whose params differ from
    /// the shipped file is an error: versions never change.
    pub async fn sync_shipped() -> laravel::Result<()> {
        Self::sync(&SHIPPED).await
    }

    /// [`Self::sync_shipped`] over the given profile files.
    pub async fn sync(files: &[&str]) -> laravel::Result<()> {
        for json in files {
            let file = ProfileFile::parse(json)?;
            let sha = sha256_hex(file.params_json.as_bytes());
            let (key, version) = (file.key.as_str(), file.version);
            let stored: Option<String> = db::query!(
                "SELECT params_sha256 FROM appliance_profiles
                 WHERE key = {key} AND version = {version}"
            )
            .select_as::<String>()
            .await?
            .into_iter()
            .next();
            match stored {
                Some(s) if s == sha => {}
                Some(_) => {
                    return Err(laravel::Error::msg(format!(
                        "profile {key} v{version} differs from the stored version; add a new version"
                    )));
                }
                None => {
                    let id = Self::shipped_id(key, version);
                    let kind = kind_name(file.kind);
                    let (name, params) = (file.name.as_str(), file.params_json.as_str());
                    let validated = i64::from(file.validated);
                    let now = crate::support::now_ms();
                    db::query!(
                        "INSERT INTO appliance_profiles
                           (id, key, version, kind, name, validated, params, params_sha256, created_ms)
                         VALUES ({id}, {key}, {version}, {kind}, {name}, {validated}, {params},
                                 {sha}, {now})"
                    )
                    .insert()
                    .await?;
                }
            }
        }
        Ok(())
    }

    pub async fn find_by_id(id: Uuid) -> laravel::Result<Option<Self>> {
        Self::query().filter(Self::id.eq(id)).first().await
    }

    /// The newest `general-{kind}` version: the default for a new machine (US5-AS1).
    pub async fn latest_general(kind: MachineKind) -> laravel::Result<Self> {
        let key = format!("general-{}", kind_name(kind));
        Self::query()
            .filter(Self::key.eq(key.clone()))
            .order_by(Self::version.desc())
            .first()
            .await?
            .ok_or_else(|| laravel::Error::msg(format!("no {key} profile is stored")))
    }

    /// Every stored version, by kind, key and newest version first.
    pub async fn listed() -> laravel::Result<Vec<Self>> {
        let mut all = Self::query().get().await?;
        all.sort_by(|a, b| {
            (kind_name(a.kind), &a.key, std::cmp::Reverse(a.version)).cmp(&(
                kind_name(b.kind),
                &b.key,
                std::cmp::Reverse(b.version),
            ))
        });
        Ok(all)
    }

    /// `abandon_quiet_ms` of each machine of `shop`, by its profile.
    pub async fn quiet_ms_in(shop: Uuid) -> laravel::Result<HashMap<Uuid, i64>> {
        let machines = Machine::query()
            .filter(Machine::shop_id.eq(shop))
            .get()
            .await?;
        let used = Self::id.is_in(machines.iter().map(|m| m.profile_id));
        let mut quiet = HashMap::new();
        for profile in Self::query().filter(used).get().await? {
            quiet.insert(profile.id, profile.parsed()?.abandon_quiet_ms());
        }
        let of = |m: Machine| Some((m.id, *quiet.get(&m.profile_id)?));
        Ok(machines.into_iter().filter_map(of).collect())
    }

    pub fn parsed(&self) -> laravel::Result<ProfileParams> {
        ProfileParams::parse(self.kind, &self.params)
    }
}

fn kind_name(kind: MachineKind) -> &'static str {
    match kind {
        MachineKind::Washer => "washer",
        MachineKind::Dryer => "dryer",
    }
}

fn bad(e: serde_json::Error) -> laravel::Error {
    laravel::Error::msg(format!("bad profile: {e}"))
}
