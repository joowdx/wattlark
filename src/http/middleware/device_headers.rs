//! What a tablet learns from any answer (013 contracts/device-records.md).

use laravel::http::{Next, Request, Response, middleware};

use crate::actions::phone_records;
use crate::http::guards::current_session;
use crate::support::now_ms;

/// The server's time, by which the app works out when a record was made (research R10).
#[middleware]
pub async fn server_time(request: Request, next: Next) -> Response {
    let response = next.run(request).await;
    response.with_header("x-wattlark-now", now_ms().to_string())
}

/// The highest number stored from the tablet. Read before the answer, so that the answer has at least
/// every record up to it: the app adds the later ones itself.
#[middleware]
pub async fn last_record(request: Request, next: Next) -> laravel::Result<Response> {
    let phone = current_session(&request).await?.phone_id;
    let through = phone_records::last_seq(phone).await?;
    let response = next.run(request).await;
    Ok(response.with_header("x-wattlark-through", through.to_string()))
}
