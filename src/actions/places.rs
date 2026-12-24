//! Where a sale or a payment goes. An attendant's go into their open shift; the owner's into
//! whichever is open, or into none (011 research R1).

use laravel::prelude::*;
use laravel::str::Uuid;

use super::{Made, Refusal};
use crate::models::Shift;

#[derive(Clone, Copy)]
pub enum Place<'a> {
    /// The attendant's own shift, open unless the record was made without the server.
    Shift(&'a Shift),
    /// The owner's page: the open shift it showed, or none. What is recorded is refused when that is
    /// no longer so, so it never lands where the owner was not told.
    Shown { shop: Uuid, shift: Option<Uuid> },
}

/// What goes there.
#[derive(Clone, Copy)]
pub(super) enum Entering {
    Sale,
    Payment,
}

impl Entering {
    const fn noun(self) -> &'static str {
        match self {
            Self::Sale => "sale",
            Self::Payment => "payment",
        }
    }
}

impl Place<'_> {
    pub(super) fn shop(&self) -> Uuid {
        match self {
            Self::Shift(shift) => shift.shop_id,
            Self::Shown { shop, .. } => *shop,
        }
    }

    /// The shift it is stored in; None stores it with no shift.
    pub(super) async fn shift_for(
        &self,
        what: Entering,
        made: &Made,
    ) -> laravel::Result<Option<Shift>> {
        match *self {
            Self::Shift(shift) => {
                let shift = Shift::find(shift.id).await?;
                let shift = shift.filter(|s| s.is_open() || made.waited());
                Ok(Some(shift.or_abort(404)?))
            }
            Self::Shown { shop, shift: shown } => {
                let open = Shift::open_in(shop).await?;
                if open.as_ref().map(|s| s.id) == shown {
                    Ok(open)
                } else {
                    Err(changed(what, shop, shown, open).await?)
                }
            }
        }
    }
}

/// `409 sale_place_changed`, saying where it would go now.
async fn changed(
    what: Entering,
    shop: Uuid,
    shown: Option<Uuid>,
    open: Option<Shift>,
) -> laravel::Result<laravel::Error> {
    let what = what.noun();
    let message = if let Some(shift) = open {
        format!(
            "{} has opened a shift. This {what} will go into it. Record it again to confirm.",
            shift.attendant().await?
        )
    } else {
        let closed = match shown {
            Some(id) => Shift::find(id).await?.filter(|s| s.shop_id == shop),
            None => None,
        };
        let whose = match closed {
            Some(shift) => format!("{}'s", shift.attendant().await?),
            None => "That".to_owned(),
        };
        format!(
            "{whose} shift has closed. This {what} will go under your name with no shift. \
             Record it again to confirm."
        )
    };
    Ok(Refusal::conflict("sale_place_changed", "_form", message))
}
