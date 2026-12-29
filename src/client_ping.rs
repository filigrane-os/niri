//! Finding the windows whose client no longer answers (xdg_wm_base ping).
//!
//! A client answers a ping from its own event loop, so a client stuck in a computation or stopped
//! does not. Pings are only sent when somebody asks ([`niri_ipc::Request::UnresponsiveWindows`]),
//! never in the background.

use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use smithay::utils::SERIAL_COUNTER;
use smithay::wayland::shell::xdg::ShellClient;

use crate::niri::Niri;

/// How long a client may leave a ping unanswered before it counts as unresponsive.
pub const LIMIT: Duration = Duration::from_secs(2);

/// When the ping in progress was sent; `None` once answered.
#[derive(Default)]
struct PingSent(Mutex<Option<Instant>>);

fn with_ping<T>(client: &ShellClient, f: impl FnOnce(&mut Option<Instant>) -> T) -> Option<T> {
    client
        .with_data(|data| {
            let sent = data.get_or_insert_threadsafe(PingSent::default);
            f(&mut sent.0.lock().unwrap_or_else(PoisonError::into_inner))
        })
        .ok()
}

pub fn on_pong(client: &ShellClient) {
    with_ping(client, |sent| *sent = None);
}

impl Niri {
    /// Pings the client of every window, except those that already have a ping to answer.
    pub fn ping_windows(&self, now: Instant) {
        for (_, mapped) in self.layout.windows() {
            let client = mapped.toplevel().client();
            // Fails when the previous ping is still unanswered: its date is the one that counts.
            if client.send_ping(SERIAL_COUNTER.next_serial()).is_ok() {
                with_ping(&client, |sent| *sent = Some(now));
            }
        }
    }

    /// Ids of the windows whose client is unresponsive, or `None` while some may still answer in
    /// time.
    pub fn unresponsive_windows(&self, now: Instant) -> Option<Vec<u64>> {
        let mut ids = Vec::new();
        for (_, mapped) in self.layout.windows() {
            let sent = with_ping(&mapped.toplevel().client(), |sent| *sent).flatten();
            match sent {
                Some(sent) if now.saturating_duration_since(sent) < LIMIT => return None,
                Some(_) => ids.push(mapped.id().get()),
                None => (),
            }
        }
        Some(ids)
    }
}
