//! What an attendant does from the shop's phone (010 FR-023): the policy the app's routes check,
//! then the action the browser counter runs too. A refusal comes back as its error.

use app::actions::places::Place;
use app::actions::sale_payments::{NewPayment, NewReference};
use app::actions::sales::{NewLine, NewSale};
use app::actions::{Made, sales, shift_closings, shifts, void_requests};
use app::models::{RefSource, Sale, SalePolicy, Shift, ShiftPolicy, User, VoidRequest};
use app::services::Clock;
use app::support::Money;
use laravel::auth::Authorizable;
use laravel::str::Uuid;

use super::{Line, Pos};

/// The server's wall clock now; a test may have swapped in a manual one.
pub async fn wall_ms() -> i64 {
    laravel::resolve::<dyn Clock>().await.unwrap().wall_ms()
}

/// The status a refused request answers with.
pub fn status<T: std::fmt::Debug>(result: laravel::Result<T>) -> u16 {
    result.expect_err("refused").status().as_u16()
}

/// Opens the shift of `p`'s shop; the phone belongs to that shop, so another shop is not found.
pub async fn open(user: &User, p: &Pos, float_minor: i64) -> laravel::Result<Shift> {
    if user.shop_id != Some(p.shop.id) {
        return Err(laravel::abort(404));
    }
    shifts::open(
        user,
        p.shop.id,
        Money(float_minor),
        None,
        &Made::at(wall_ms().await),
    )
    .await
}

fn by_gcash(version: Uuid, number: &str) -> NewPayment {
    NewPayment::Method {
        version,
        reference: Some(NewReference {
            number: number.to_owned(),
            source: RefSource::Typed,
            read: None,
        }),
        photo: None,
    }
}

pub async fn sell(
    user: &User,
    shift: &Shift,
    key: &str,
    reference: Option<&str>,
    lines: &[Line],
) -> laravel::Result<Sale> {
    user.authorize(ShiftPolicy::record_sale, shift).await?;
    let new = NewSale {
        submit_key: key.to_owned(),
        payment: reference.map_or(NewPayment::Cash, |number| by_gcash(lines[0].gcash, number)),
        lines: lines
            .iter()
            .map(|line| NewLine {
                item_id: line.item,
                quantity: line.quantity,
                shown_minor: line.shown_minor,
                parts: Vec::new(),
                asked: None,
                taken: Default::default(),
                add_ons: Vec::new(),
            })
            .collect(),
        order_number: None,
        name: None,
    };
    sales::record(
        user,
        Place::Shift(shift),
        new,
        None,
        &Made::at(wall_ms().await),
    )
    .await
}

pub async fn close(user: &User, shift: &Shift, counted_minor: i64) -> laravel::Result<Shift> {
    user.authorize(ShiftPolicy::close, shift).await?;
    shift_closings::close(
        user,
        shift,
        Money(counted_minor),
        None,
        &Made::at(wall_ms().await),
    )
    .await
}

pub async fn request_void(user: &User, sale: &Sale, reason: &str) -> laravel::Result<VoidRequest> {
    user.authorize(SalePolicy::request_void, sale).await?;
    void_requests::request(user, sale, reason, None, &Made::at(wall_ms().await)).await
}
