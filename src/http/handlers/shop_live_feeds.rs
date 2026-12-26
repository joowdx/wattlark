//! A shop's live stream (`GET /api/shops/{shop}/live`, `GET /shops/{shop}/live`): each meter's
//! current state and reading, then every change of them and of the queue as it happens (compat.md §9;
//! 014 research R16).

use laravel::http::sse::{Event, EventStream};
use laravel::prelude::*;
use tokio::sync::broadcast::error::RecvError;

use crate::http::resources::LiveEvent;
use crate::models::{Shop, User};
use crate::services::{Clock, LiveFeed, LiveKind, LiveMsg, QueueNews};

pub async fn show(
    _: Authenticated<User>,
    shop: Shop,
    feed: Inject<LiveFeed>,
    news: Inject<QueueNews>,
    clock: Inject<dyn Clock>,
) -> EventStream {
    // Subscribed before the snapshot, so no change falls between the two.
    let mut meters = feed.subscribe();
    let mut queue = news.subscribe();
    let opening = LiveEvent::opening(shop.id, feed.snapshot());
    EventStream::channel(async move |sender| {
        for event in opening {
            sender.send(Event::from(event)).await?;
        }
        loop {
            let event = tokio::select! {
                msg = meters.recv() => match msg {
                    Ok(msg) => of_meter(&shop, &msg, clock.wall_ms()).await,
                    Err(RecvError::Lagged(_)) => continue,
                    Err(RecvError::Closed) => return Ok(()),
                },
                change = queue.recv() => match change {
                    Ok(change) => LiveEvent::queue(shop.id, change),
                    // The next change says the same.
                    Err(RecvError::Lagged(_)) => continue,
                    Err(RecvError::Closed) => return Ok(()),
                },
            };
            if let Some(event) = event {
                sender.send(Event::from(event)).await?;
            }
        }
    })
    .without_end_event()
    .with_header("cache-control", "no-store")
}

async fn of_meter(shop: &Shop, msg: &LiveMsg, now_ms: i64) -> Option<LiveEvent> {
    let LiveKind::Cycle { .. } = msg.kind else {
        return LiveEvent::change(shop.id, msg);
    };
    let read = LiveEvent::cycle(shop, msg, now_ms).await;
    read.unwrap_or_else(|e| {
        tracing::warn!(error = %e, "cannot read the changed cycle");
        None
    })
}
