//! A shift's counted drawer when it closes (003 US1), typed like `500.00`; zero is allowed (research
//! R3).

use crate::models::ShiftPolicy;
use crate::rules::Amount;
use crate::support::Money;

#[laravel::input]
#[validate(authorize(ShiftPolicy::close, route("shift")))]
pub struct CloseShift {
    #[validate(required.message("Type the cash you counted, like 1700.00."), Amount::any())]
    pub counted: String,
}

impl CloseShift {
    pub fn counted(&self) -> Money {
        Money::parse(&self.counted).expect("checked by the amount rule")
    }
}

/// The owner's shift list filters as typed (003 AS4-2): one person and a range of the shop's
/// days, kept so the form shows what the address says.
#[laravel::query]
#[derive(serde::Serialize)]
pub struct ShiftFilter {
    pub attendant: Option<String>,
    pub from: Option<String>,
    pub to: Option<String>,
}

impl ShiftFilter {
    pub fn attendant(&self) -> Option<laravel::str::Uuid> {
        self.attendant.as_deref()?.trim().parse().ok()
    }
}

/// The item totals' range of the shop's days as typed (003 AS4-5).
#[laravel::query]
#[derive(serde::Serialize)]
pub struct ItemSalesFilter {
    pub from: Option<String>,
    pub to: Option<String>,
}

/// How the item totals show packages (018 FR-023).
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ItemSalesView {
    /// A row for each package.
    Sold,
    /// What was in packages is in the items' own rows.
    Items,
}

/// The view that the address says; as sold when it says none that there is.
#[laravel::query]
pub struct ItemSalesViewFilter {
    pub view: Option<String>,
}

impl ItemSalesViewFilter {
    pub fn view(&self) -> ItemSalesView {
        match self.view.as_deref() {
            Some("items") => ItemSalesView::Items,
            _ => ItemSalesView::Sold,
        }
    }
}

/// Whose sales a no-shift day shows; everyone's when not given.
#[laravel::query]
pub struct NoShiftFilter {
    pub owner: Option<String>,
}

impl NoShiftFilter {
    /// `Some(None)` when not given, `None` when it is no id.
    pub fn owner(&self) -> Option<Option<laravel::str::Uuid>> {
        match &self.owner {
            Some(id) => id.trim().parse().ok().map(Some),
            None => Some(None),
        }
    }
}
