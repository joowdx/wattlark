//! The attendants of a shop (003 AS2-1 to AS2-3): list, add, disable and enable. The password is
//! never a prop, flash or old input.

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::actions::attendants::{self, NewAttendant};
use crate::http::requests::attendants::{StoreAttendant, UpdateAttendant};
use crate::http::resources::AttendantRow;
use crate::models::{Role, Shift, Shop, User};
use crate::services::{Clock, Secret};

pub async fn index(_: Authenticated<User>, shop: Shop) -> laravel::Result<Page> {
    let opener = Shift::open_in(shop.id).await?.map(|s| s.opened_by);
    let attendants: Vec<AttendantRow> = User::query()
        .filter(User::shop_id.eq(shop.id))
        .filter(User::role.eq(Role::Attendant))
        .order_by(User::username)
        .get()
        .await?
        .into_iter()
        .map(|u| {
            let open = opener == Some(u.id);
            AttendantRow::new(u, open)
        })
        .collect();
    Ok(inertia::render("Attendants", props! { attendants }))
}

pub async fn store(
    Authenticated(owner): Authenticated<User>,
    shop: Shop,
    clock: Inject<dyn Clock>,
    Valid(input): Valid<StoreAttendant>,
) -> laravel::Result<Redirect> {
    let new = NewAttendant {
        shop: shop.id,
        username: input.username,
        password: Secret::new(input.password),
    };
    let user = attendants::create(owner.id, new, clock.wall_ms()).await?;
    inertia::flash("success", format!("Attendant {} added.", user.username))?;
    Ok(redirect!(index, shop.id))
}

pub async fn update(
    Authenticated(owner): Authenticated<User>,
    user: User,
    Valid(input): Valid<UpdateAttendant>,
) -> laravel::Result<Redirect> {
    let shop = managed(&user)?;
    attendants::set_enabled(owner.id, &user, input.enabled).await?;
    let done = if input.enabled { "enabled" } else { "disabled" };
    inertia::flash("success", format!("{} {done}.", user.username))?;
    Ok(redirect!(index, shop))
}

/// The attendant's shop; any other user is not found here, the owner's own account included.
pub fn managed(user: &User) -> laravel::Result<laravel::str::Uuid> {
    match (user.is_attendant(), user.shop_id) {
        (true, Some(shop)) => Ok(shop),
        _ => laravel::abort!(404),
    }
}
