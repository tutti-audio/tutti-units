//! `Param<V>` is `Send + Sync` for every value: the cell is shared across threads on its own
//! terms, and the marker is a `fn() -> V`.

use std::rc::Rc;

use tutti_param::{DeclaredUnit, Param, ParamCell, ParamKey, Stepped};
use tutti_units::{Db, Hz, Q, Seconds};

#[derive(Clone, Copy, Debug, PartialEq, Stepped)]
enum Mode {
    A,
    B,
}

fn send_sync<T: Send + Sync + 'static>() {}

#[test]
fn every_public_type_is_send_and_sync() {
    send_sync::<ParamCell>();
    send_sync::<Param<Hz>>();
    send_sync::<Param<Db>>();
    send_sync::<Param<Q>>();
    send_sync::<Param<Seconds>>();
    send_sync::<Param<bool>>();
    send_sync::<Param<Mode>>();
    send_sync::<DeclaredUnit>();
}

/// A key holds only an id: it is `Send + Sync` over a struct and a unit that are neither.
#[test]
fn a_key_is_send_and_sync_over_a_struct_that_is_not() {
    send_sync_no_static::<ParamKey<Rc<()>, Rc<()>>>();
    send_sync_no_static::<ParamKey<dyn core::any::Any, Hz>>();
}

fn send_sync_no_static<T: Send + Sync>() {}
