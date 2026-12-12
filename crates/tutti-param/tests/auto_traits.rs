//! `Param<U>` is `Send + Sync` for every unit, whatever `U` is: the marker is a `fn() -> U`,
//! so the cell is shared across threads on its own terms and not on the unit's.

use core::cell::Cell;
use core::marker::PhantomData;

use std::rc::Rc;

use tutti_param::{DeclaredUnit, Ids, Param, ParamCell, ParamKey, Reading, Row};
use tutti_units::{Db, Hz, Q, Seconds, Unit};

fn send_sync<T: Send + Sync + 'static>() {}

#[test]
fn every_public_type_is_send_and_sync() {
    send_sync::<ParamCell>();
    send_sync::<Param<Hz>>();
    send_sync::<Param<Db>>();
    send_sync::<Param<Q>>();
    send_sync::<Param<Seconds>>();
    send_sync::<DeclaredUnit>();
    send_sync::<Reading>();
    send_sync::<Row>();
    send_sync::<Ids>();
}

/// A key holds only an id: it is `Send + Sync` over a struct and a unit that are neither.
#[test]
fn a_key_is_send_and_sync_over_a_struct_that_is_not() {
    send_sync_no_static::<ParamKey<Rc<()>, Rc<()>>>();
    send_sync_no_static::<ParamKey<dyn core::any::Any, Hz>>();
}

/// The marker does not borrow the unit's auto traits: a `Param` over a unit that is not `Sync`
/// is still `Send + Sync`, which is the reason for `fn() -> U`.
#[test]
fn a_param_is_send_and_sync_over_a_unit_that_is_not() {
    #[derive(Clone, Copy, Debug, PartialEq)]
    struct Odd(f64, PhantomData<Cell<()>>);
    impl tutti_units::Quantity for Odd {
        fn get(self) -> f64 {
            self.0
        }
    }
    impl Unit for Odd {
        fn from_raw(v: f64) -> Self {
            Odd(v, PhantomData)
        }
    }
    send_sync_no_static::<Param<Odd>>();
}

fn send_sync_no_static<T: Send + Sync>() {}
