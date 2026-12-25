//! `GET /payments/{later_payment}/photo` (014 US8), for the owner; for the app at `receipt-photo`.

use laravel::http::Response;
use laravel::prelude::*;

use super::receipt_photos;
use crate::models::{LaterPayment, LaterPaymentPolicy, User};

pub async fn show(
    Authenticated(user): Authenticated<User>,
    payment: LaterPayment,
) -> laravel::Result<Response> {
    user.authorize(LaterPaymentPolicy::view, &payment).await?;
    receipt_photos::jpeg((&payment).into()).await
}
