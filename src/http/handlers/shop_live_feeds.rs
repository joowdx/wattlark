//! A shop's live stream (`GET /api/shops/{shop}/live`, `GET /shops/{shop}/live`): each plug's
//! current state and reading, then every change as it happens (compat.md §9).

use laravel::http::sse::{Event, EventStream};
use laravel::prelude::*;
use tokio::sync::broadcast::error::RecvError;

use crate::http::resources::LiveEvent;
use crate::models::{Shop, User};
use crate::services::{Clock, LiveFeed, LiveKind};

pub async fn show(
    _: Authenticated<User>,
    shop: Shop,
    feed: Inject<LiveFeed>,
    clock: Inject<dyn Clock>,
) -> EventStream {
    // Subscribed before the snapshot, so no change falls between the two.
    let mut changes = feed.subscribe();
    let opening = LiveEvent::opening(shop.id, feed.snapshot());
    EventStream::channel(async move |sender| {
        for event in opening {
            sender.send(Event::from(event)).await?;
        }
        loop {
            let msg = match changes.recv().await {
                Ok(msg) => msg,
                Err(RecvError::Lagged(_)) => continue,
                Err(RecvError::Closed) => return Ok(()),
            };
            let event = match msg.kind {
                LiveKind::Cycle { .. } => LiveEvent::cycle(&shop, &msg, clock.wall_ms())
                    .await
                    .unwrap_or_else(|e| {
                        tracing::warn!(error = %e, "cannot read the changed cycle");
                        None
                    }),
                _ => LiveEvent::change(shop.id, &msg),
            };
            if let Some(event) = event {
                sender.send(Event::from(event)).await?;
            }
        }
    })
    .without_end_event()
}
