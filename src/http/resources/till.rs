use laravel::str::Uuid;
use serde::Serialize;

use super::CounterMethod;
use crate::models::{Shift, Shop, User};

/// Where the money that the owner takes goes, and what it can be paid with.
#[derive(Debug, Serialize)]
pub struct Till {
    pub open_shift: Option<OpenShift>,
    pub methods: Vec<CounterMethod>,
}

/// The shift the owner's sales and payments go into, and who else has one open (013 AS6-3).
#[derive(Debug, Serialize)]
pub struct OpenShift {
    pub id: Uuid,
    pub attendant: String,
    pub opened_ms: i64,
    pub others: Vec<String>,
}

impl Till {
    pub async fn of(shop: &Shop) -> laravel::Result<Self> {
        let open = Shift::all_open(shop.id).await?;
        let names = User::names(open.iter().map(|s| s.opened_by).collect::<Vec<_>>()).await?;
        let name = |s: &Shift| names.get(&s.opened_by).cloned().unwrap_or_default();
        Ok(Self {
            open_shift: open.split_first().map(|(shift, others)| OpenShift {
                id: shift.id,
                attendant: name(shift),
                opened_ms: shift.opened_ms,
                others: others.iter().map(name).collect(),
            }),
            methods: CounterMethod::for_shop(shop).await?,
        })
    }
}
