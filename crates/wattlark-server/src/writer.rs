//! The single writer for readings and witness events (research.md R11). Pollers send operations
//! over a channel; the writer commits them in batches, at most one transaction per `window`.

use std::time::Duration;

use tokio::sync::{mpsc, oneshot};
use tokio::task::JoinHandle;
use wattlark_core::{DeviceId, EventId, MachineId, Reading, ShopId};

use crate::store::Store;
use crate::store::events::{self, CloseEvent, NewEvent};

pub enum WriteOp {
    Reading {
        device: DeviceId,
        shop: ShopId,
        machine: Option<MachineId>,
        reading: Reading,
    },
    OpenEvent {
        event: NewEvent,
        reply: oneshot::Sender<Result<EventId, String>>,
    },
    CloseEvent(CloseEvent),
    /// Acknowledged once everything sent before it is committed.
    Flush(oneshot::Sender<()>),
}

#[derive(Clone)]
pub struct WriterHandle {
    tx: mpsc::Sender<WriteOp>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("the writer has stopped")]
pub struct WriterGone;

impl WriterHandle {
    pub async fn reading(
        &self,
        device: DeviceId,
        shop: ShopId,
        machine: Option<MachineId>,
        reading: Reading,
    ) -> Result<(), WriterGone> {
        self.tx
            .send(WriteOp::Reading {
                device,
                shop,
                machine,
                reading,
            })
            .await
            .map_err(|_| WriterGone)
    }

    pub async fn open_event(&self, event: NewEvent) -> Result<EventId, WriterGone> {
        let (reply, rx) = oneshot::channel();
        self.tx
            .send(WriteOp::OpenEvent { event, reply })
            .await
            .map_err(|_| WriterGone)?;
        match rx.await {
            Ok(Ok(id)) => Ok(id),
            Ok(Err(e)) => {
                tracing::error!(error = %e, "event insert failed");
                Err(WriterGone)
            }
            Err(_) => Err(WriterGone),
        }
    }

    pub async fn close_event(&self, close: CloseEvent) -> Result<(), WriterGone> {
        self.tx
            .send(WriteOp::CloseEvent(close))
            .await
            .map_err(|_| WriterGone)
    }

    /// Waits until every operation sent before this call is committed.
    pub async fn flush(&self) -> Result<(), WriterGone> {
        let (ack, rx) = oneshot::channel();
        self.tx
            .send(WriteOp::Flush(ack))
            .await
            .map_err(|_| WriterGone)?;
        rx.await.map_err(|_| WriterGone)
    }
}

/// Starts the writer. `window` is how long it gathers readings before committing (1 s in
/// production, zero in tests); event opens and flushes commit at once.
pub fn spawn(store: Store, window: Duration) -> (WriterHandle, JoinHandle<()>) {
    let (tx, rx) = mpsc::channel(4096);
    let task = tokio::spawn(run(store, rx, window));
    (WriterHandle { tx }, task)
}

fn urgent(op: &WriteOp) -> bool {
    matches!(op, WriteOp::OpenEvent { .. } | WriteOp::Flush(_))
}

async fn run(store: Store, mut rx: mpsc::Receiver<WriteOp>, window: Duration) {
    let mut batch: Vec<WriteOp> = Vec::with_capacity(256);
    loop {
        if rx.recv_many(&mut batch, 1024).await == 0 {
            break;
        }
        if !window.is_zero() && !batch.iter().any(urgent) {
            let deadline = tokio::time::Instant::now() + window;
            while !batch.iter().any(urgent) {
                match tokio::time::timeout_at(deadline, rx.recv_many(&mut batch, 1024)).await {
                    Ok(0) | Err(_) => break,
                    Ok(_) => {}
                }
            }
        }
        commit(&store, std::mem::take(&mut batch)).await;
    }
}

async fn commit(store: &Store, ops: Vec<WriteOp>) {
    let mut acks = Vec::new();
    let mut replies = Vec::new();
    let mut work = Vec::new();
    for op in ops {
        match op {
            WriteOp::Flush(ack) => acks.push(ack),
            other => work.push(other),
        }
    }
    if !work.is_empty() {
        match apply_all(store, &work).await {
            Ok(ids) => replies.extend(ids),
            Err(e) => {
                // One bad row must not lose the batch: retry each operation on its own.
                tracing::warn!(error = %e, "batch failed; retrying one by one");
                for op in &work {
                    match apply_all(store, std::slice::from_ref(op)).await {
                        Ok(ids) => replies.extend(ids),
                        Err(e) => {
                            tracing::error!(error = %e, "write dropped");
                            replies.push(Err(e.to_string()));
                        }
                    }
                }
            }
        }
        let mut replies = replies.into_iter();
        for op in work {
            if let WriteOp::OpenEvent { reply, .. } = op {
                let _ = reply.send(replies.next().unwrap_or(Err("lost".into())));
            }
        }
    }
    for ack in acks {
        let _ = ack.send(());
    }
}

/// Applies ops in one transaction; returns one result per OpenEvent, in order.
async fn apply_all(
    store: &Store,
    ops: &[WriteOp],
) -> Result<Vec<Result<EventId, String>>, sqlx::Error> {
    let mut tx = store.begin().await?;
    let mut ids = Vec::new();
    for op in ops {
        match op {
            WriteOp::Reading {
                device,
                shop,
                machine,
                reading: r,
            } => {
                sqlx::query(
                    "INSERT OR IGNORE INTO readings
                       (device_id, ts_ms, shop_id, machine_id, power_w, voltage_v, current_a, relay_on)
                     VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
                )
                .bind(device.0)
                .bind(r.ts_ms)
                .bind(shop.0)
                .bind(machine.map(|m| m.0))
                .bind(r.power_w)
                .bind(r.voltage_v)
                .bind(r.current_a)
                .bind(r.relay_on)
                .execute(&mut *tx)
                .await?;
            }
            WriteOp::OpenEvent { event, .. } => ids.push(Ok(events::insert(&mut tx, event).await?)),
            WriteOp::CloseEvent(c) => events::close(&mut tx, c).await?,
            WriteOp::Flush(_) => {}
        }
    }
    tx.commit().await?;
    Ok(ids)
}
