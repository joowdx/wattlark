//! `rav1d` 1.1.0 panics on every damaged picture (`decode.rs:4997`), behind a C interface that no
//! panic can leave: the whole server would end. So it works on a thread of its own, and a panic
//! there stops that thread for good before it gets to the interface. What it held stays taken
//! until the server starts again, so only so much of that is allowed. It holds the lock of the panic
//! hook too: from then on nothing may set or take the hook, or it waits without end.

use std::cell::Cell;
use std::sync::Once;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::channel;
use std::time::Duration;
use std::{panic, thread};

/// A decoder whose own helpers died waits for them without end.
const LONGEST: Duration = Duration::from_secs(30);
const MAX_LOST_PIXELS: u64 = 150_000_000;
/// What a thread and its decoder hold for even the smallest picture.
const LEAST_LOST: u64 = 5_000_000;

static LOST_PIXELS: AtomicU64 = AtomicU64::new(0);

thread_local! {
    static GIVE_UP: Cell<Option<Box<dyn FnOnce()>>> = const { Cell::new(None) };
}

/// What `decode` makes of a picture of so many pixels, or `None` when it panics or never ends.
pub(super) fn contained<T: Send + 'static>(
    pixels: u64,
    decode: impl FnOnce() -> T + Send + 'static,
) -> Option<T> {
    static HOOK: Once = Once::new();
    HOOK.call_once(stop_thread_at_panic);
    let pixels = pixels.max(LEAST_LOST);
    if LOST_PIXELS.load(Ordering::Relaxed) + pixels > MAX_LOST_PIXELS {
        tracing::error!("no more AVIF pictures are read until the server starts again");
        return None;
    }
    let (sender, answer) = channel();
    let nothing = sender.clone();
    let work = move || {
        GIVE_UP.set(Some(Box::new(move || drop(nothing.send(None)))));
        let decoded = decode();
        GIVE_UP.set(None);
        drop(sender.send(Some(decoded)));
    };
    thread::Builder::new()
        .name("avif".into())
        .spawn(work)
        .ok()?;
    let decoded = answer.recv_timeout(LONGEST).ok().flatten();
    if decoded.is_none() {
        LOST_PIXELS.fetch_add(pixels, Ordering::Relaxed);
    }
    decoded
}

fn stop_thread_at_panic() {
    let report = panic::take_hook();
    panic::set_hook(Box::new(move |panic| {
        report(panic);
        if let Some(give_up) = GIVE_UP.take() {
            give_up();
            loop {
                thread::park();
            }
        }
    }));
}
