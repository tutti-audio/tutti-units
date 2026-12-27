//! A mixing desk with motor faders: the app moves faders, a hand moves them too, and the desk is
//! sent only what the app moved, whether sound is running or not.
//!
//! `cargo run -p tutti-param --features notify --example mixing_desk`

use std::future::Future;
use std::pin::pin;
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Wake, Waker};
use std::thread;

use tutti_param::tutti_units::Normalized;
use tutti_param::{ParamWrites, Stamp, bank};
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

/// Faders to move, and the stamp the desk gives back once it has moved them.
type Batch = (Vec<(usize, f64)>, Stamp);

/// What the desk says, in the order it says it.
enum FromDesk {
    /// A hand moved a fader.
    Moved(usize, f64),
    /// The faders of the batch with this stamp are where the app put them.
    Done(Stamp),
    /// Where a fader is that was asked about, with the stamp of the question.
    Is(usize, f64, Stamp),
}

/// Takes what the desk says. Returns the question to put to it, if the app and the desk may
/// differ.
fn hear(writes: &mut ParamWrites, caught_up: &mut Stamp, said: FromDesk) -> Option<usize> {
    let (fader, position, since) = match said {
        FromDesk::Done(stamp) => {
            *caught_up = stamp;
            return None;
        }
        // Unasked: the desk had seen what it had answered for, and no more for certain.
        FromDesk::Moved(fader, position) => (fader, position, *caught_up),
        FromDesk::Is(fader, position, asked) => (fader, position, asked),
    };
    let is_followed = writes.follow(fader, position, since);
    (!is_followed && !writes.is_written(fader)).then_some(fader)
}

fn main() {
    let (params, writes) = bank((0..FADERS).map(|_| 0.0));
    let (notifiers, tick) = Notifiers::new();
    let (notifier, mut listener) = notifiers.notifier();
    assert!(writes.set_notifier(notifier).is_ok(), "the first");
    let ticking = tick.map(|tick| thread::spawn(move || tick.run()));
    let mut caught_up = writes.stamp();
    let writes = Arc::new(Mutex::new(writes));

    // The thread that talks to the desk. With sound running, the audio thread would drain at the
    // start of each block instead; the reader is the same.
    let (to_desk, desk) = mpsc::channel::<Batch>();
    let serving = thread::spawn({
        let writes = Arc::clone(&writes);
        move || {
            for _ in 0..2 {
                wait(&mut listener);
                let mut moves = Vec::new();
                let mut writes = writes.lock().expect("no panic");
                writes.drain(|fader, position| {
                    moves.push((fader, position));
                    true
                });
                to_desk.send((moves, writes.stamp())).expect("a desk");
            }
        }
    });
    let fader = |index| params.param::<Normalized>(index).expect("a fader");

    // The app moves a fader, and the desk does.
    fader(7).store(Normalized::MAX);
    let (moves, stamp) = desk.recv().expect("a batch");
    assert_eq!(moves, [(7, 1.0)]);
    let writes_now = || writes.lock().expect("no panic");
    hear(&mut writes_now(), &mut caught_up, FromDesk::Done(stamp));

    // The app moves another. A hand moves the same one before the desk hears of it.
    fader(FADERS - 1).store(Normalized::MAX);
    let (moves, stamp) = desk.recv().expect("a batch");
    let said = FromDesk::Moved(FADERS - 1, 0.25);
    let question = hear(&mut writes_now(), &mut caught_up, said);
    assert_eq!(question, Some(FADERS - 1), "too old to follow");
    let asked = writes_now().stamp();

    // The desk moves the fader where the app said, and answers for that and then the question.
    let position = moves[0].1;
    hear(&mut writes_now(), &mut caught_up, FromDesk::Done(stamp));
    let said = FromDesk::Is(FADERS - 1, position, asked);
    assert_eq!(hear(&mut writes_now(), &mut caught_up, said), None);
    assert_eq!(fader(FADERS - 1).load(), Normalized::MAX);

    // A hand moves a third: the app sees it, and it is not sent back.
    let said = FromDesk::Moved(12, 0.25);
    assert_eq!(hear(&mut writes_now(), &mut caught_up, said), None);
    assert_eq!(fader(12).load().get(), 0.25);
    assert!(!params.has_writes());
    println!("sent to the desk what the app moved, and followed the hands");

    serving.join().expect("it ends");
    drop(notifiers);
    if let Some(ticking) = ticking {
        ticking.join().expect("the tick ends");
    }
}
