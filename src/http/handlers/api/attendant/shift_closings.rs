use laravel::prelude::*;
use laravel::validation::ValidRequest;

use super::{app_sales, own_shift_or_refuse};
use crate::actions::{Made, shift_closings};
use crate::http::guards::current_session;
use crate::http::requests::app_shifts::CloseAppShift;
use crate::http::resources::{AppClosing, AppShift, ShiftSummary};
use crate::models::{EndReason, PhoneSession, Sale, Shop, User};
use crate::support::{Money, now_ms};

/// Closing the shift is the attendant's last act on the phone: the session ends `shift_closed`.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    input: ValidRequest<CloseAppShift>,
) -> laravel::Result<Json<AppClosing>> {
    let session = current_session(input.request()).await?;
    let shift = own_shift_or_refuse(&user).await?;
    let now = now_ms();
    let counted = Money(input.counted_minor);
    let closed = shift_closings::close(
        &user,
        &shift,
        counted,
        Some(session.phone_id),
        &Made::at(now),
    )
    .await?;
    let shop = Shop::find_or_fail(closed.shop_id).await?;
    let summary = ShiftSummary::many(std::slice::from_ref(&closed), &shop.currency, now).await?;
    let sales = Sale::query()
        .filter(Sale::shift_id.eq(closed.id))
        .get()
        .await?;
    let sales = app_sales(sales, &closed, &user).await?;
    PhoneSession::end(session.id, EndReason::ShiftClosed, now).await?;
    let shift = AppShift::load(closed).await?;
    Ok(Json(AppClosing::new(shift, &summary[0], &sales)))
}
