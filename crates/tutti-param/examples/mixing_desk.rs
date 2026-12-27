//! A mixing desk with motor faders: the app moves faders, a hand moves them too, and the desk is
//! sent only what the app moved, whether sound is running or not.
//!
//! `cargo run -p tutti-param --features notify --example mixing_desk`

use std::future::Future;
use std::pin::pin;
use std::sync::Arc;
use std::sync::mpsc;
use std::task::{Context, Poll, Wake, Waker};
use std::thread;

use tutti_param::bank;
use tutti_param::tutti_units::Normalized;
use tutti_rt_notify::{Listener, Notifiers};

const FADERS: usize = 3000;

/// Wakes the thread that waits.
struct Unpark(thread::Thread);

impl Wake for Unpark {
    fn wake(self: Arc<Self>) {
        self.0.unpark();
    }
}

fn wait(listener: &mut Listener) {
    let waker = Waker::from(Arc::new(Unpark(thread::current())));
    let mut cx = Context::from_waker(&waker);
    let mut notified = pin!(listener.notified());
    while notified.as_mut().poll(&mut cx) == Poll::Pending {
        thread::park();
    }
}

fn main() {
    let (params, mut writes) = bank((0..FADERS).map(|_| 0.0));
    let (notifiers, tick) = Notifiers::new();
    let (notifier, mut listener) = notifiers.notifier();
    assert!(writes.set_notifier(notifier).is_ok(), "the first");
    let ticking = tick.map(|tick| thread::spawn(move || tick.run()));

    // The thread that talks to the desk. With sound running, the audio thread would drain at the
    // start of each block instead; the reader is the same.
    let (to_desk, desk) = mpsc::channel();
    let serving = thread::spawn(move || {
        loop {
            wait(&mut listener);
            let mut is_over = false;
            writes.drain(|fader, position| {
                is_over |= fader == FADERS - 1;
                to_desk.send((fader, position)).is_ok()
            });
            if is_over {
                break;
            }
        }
        writes
    });

    // The app moves two faders.
    let fader = |index| params.param::<Normalized>(index).expect("a fader");
    fader(7).store(Normalized::MAX);
    assert_eq!(desk.recv(), Ok((7, 1.0)));
    fader(FADERS - 1).store(Normalized::MIN);
    assert_eq!(desk.recv(), Ok((FADERS - 1, 0.0)));

    // A hand moves a third on the desk: the app sees it, and it is not sent back.
    let mut writes = serving.join().expect("it ends");
    let stamp = writes.stamp();
    assert!(writes.follow(12, 0.25, stamp));
    assert_eq!(fader(12).load().get(), 0.25);
    assert!(!params.has_writes());
    println!("sent to the desk what the app moved, and followed the hand");

    drop(notifiers);
    if let Some(ticking) = ticking {
        ticking.join().expect("the tick ends");
    }
}
