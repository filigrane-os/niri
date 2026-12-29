use std::time::{Duration, Instant};

use super::client::ClientId;
use super::*;
use crate::client_ping::LIMIT;

fn open_window(f: &mut Fixture, id: ClientId) {
    let window = f.client(id).create_window();
    let surface = window.surface.clone();
    window.commit();
    f.roundtrip(id);

    let window = f.client(id).window(&surface);
    window.attach_new_buffer();
    window.set_size(100, 100);
    window.ack_last_and_commit();
    f.double_roundtrip(id);
}

#[test]
fn only_the_client_that_leaves_the_ping_unanswered_is_unresponsive() {
    let mut f = Fixture::new();
    f.add_output(1, (1920, 1080));
    let good = f.add_client();
    open_window(&mut f, good);
    let stuck = f.add_client();
    open_window(&mut f, stuck);
    let stuck_id = f.niri().layout.windows().last().unwrap().1.id().get();

    let t = Instant::now();
    assert_eq!(f.niri().unresponsive_windows(t), Some(vec![]));

    // Nobody has had the occasion to answer yet.
    f.niri().ping_windows(t);
    assert_eq!(f.niri().unresponsive_windows(t), None);

    // One client answers; the other one doesn't read its events.
    f.client(stuck).hung = true;
    f.double_roundtrip(good);
    let just_before = t + LIMIT - Duration::from_millis(1);
    assert_eq!(f.niri().unresponsive_windows(just_before), None);
    assert_eq!(
        f.niri().unresponsive_windows(t + LIMIT),
        Some(vec![stuck_id])
    );

    // Asked again: the answer is known at once, the first ping still counts.
    f.niri().ping_windows(t + LIMIT);
    f.double_roundtrip(good);
    assert_eq!(
        f.niri().unresponsive_windows(t + LIMIT),
        Some(vec![stuck_id])
    );

    // It comes back.
    f.client(stuck).hung = false;
    f.double_roundtrip(stuck);
    assert_eq!(f.niri().unresponsive_windows(t + LIMIT), Some(vec![]));
}
