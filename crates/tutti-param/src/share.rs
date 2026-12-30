//! One setting under two names, and storing only where nobody else has stored.
//!
//! A cell is free, a follower or followed. A follower reads and writes its root's value and never
//! changes again, so there is one step to follow and never a chain.
//!
//! The role is what keeps it so among threads: a cell is claimed as a follower, and then its root
//! as followed, each by one compare and swap from free. A cell cannot be both, so of two calls
//! that would make a chain or a loop, one finds the other's claim and is refused.

use alloc::boxed::Box;
use core::sync::atomic::Ordering;

use once_cell::race::OnceBox;

use crate::sync::{AtomicF64, AtomicU8};
use crate::{Param, ParamCell, ParamValue};

const ROLE_FREE: u8 = 0;
const ROLE_FOLLOWER: u8 = 1;
const ROLE_FOLLOWED: u8 = 2;

/// What the handles of one cell have in common.
pub(crate) struct CellStorage {
    /// The number, unless the cell follows another: then the root's is used.
    pub(crate) value: AtomicF64,
    /// `ROLE_FREE`, `ROLE_FOLLOWER` or `ROLE_FOLLOWED`. It leaves `ROLE_FOLLOWER` again only where
    /// the call that claimed it is refused.
    share_role: AtomicU8,
    /// Set once, by the call that claimed `ROLE_FOLLOWER`. The box is stored with `Release` and
    /// loaded with `Acquire`, so a thread that finds the root finds it whole.
    root: OnceBox<ParamCell>,
}

impl CellStorage {
    pub(crate) fn new(value: f64) -> Self {
        Self {
            value: AtomicF64::new(value),
            share_role: AtomicU8::new(ROLE_FREE),
            root: OnceBox::new(),
        }
    }

    /// The cell this one follows.
    #[inline]
    pub(crate) fn followed_cell(&self) -> Option<&ParamCell> {
        self.root.get()
    }
}

/// Why [`ParamCell::share_with`] or [`Param::share_with`] left a cell as it was.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum ShareError {
    /// The cell follows another one already, or a call made at the same moment is at work on it
    /// or on the other.
    #[error("the cell already shares a value, or is being shared")]
    AlreadyShared,
    /// Other cells follow this one, so it cannot follow.
    #[error("other cells follow this one")]
    Followed,
    /// The cell is one of a [`bank`](crate::bank()).
    #[error("the cell is in a bank")]
    InBank,
}

/// What a [`ParamCell`] was seen to have, to give to
/// [`store_if_unchanged`](ParamCell::store_if_unchanged).
///
/// It remembers numbers, bit for bit, and not which cell they came from. [`ParamCell::seen`]
/// makes it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SeenValue {
    /// The bits a load returned.
    pub(crate) cell_bits: u64,
    /// For a cell of a bank, the bits the app stored last; else the same as `cell_bits`.
    pub(crate) app_bits: u64,
}

impl ParamCell {
    /// Makes this cell share the value of `other` from now on.
    ///
    /// Use it to have one setting under two names, such as a knob of a whole instrument that is
    /// also the knob of a filter inside it. This cell then *follows* `other`: every handle of it
    /// reads and stores the value of `other`, clones made before the call too. (That is another
    /// thing than [`ParamWrites::follow`](crate::ParamWrites::follow).) The value this cell had is
    /// gone. It cannot be undone.
    ///
    /// Call it before anything plays or uses this cell, and do all sharing from one thread. Where
    /// two threads share at once, a call can return [`ShareError::AlreadyShared`] although
    /// nothing ends up shared. Asking again is safe: a call for two cells that share already
    /// does nothing and returns `Ok`.
    ///
    /// If `other` follows a third cell, this one follows that third cell. It allocates, so keep
    /// it out of the audio callback.
    ///
    /// [`ptr_eq`](Self::ptr_eq) and [`as_ptr`](Self::as_ptr) still tell the two handles apart.
    /// Compare [`root`](Self::root)s to ask whether two cells share.
    ///
    /// # Cells of a bank
    ///
    /// A cell that is in no bank can follow one that is. Its stores are then writes of the bank's
    /// cell. A cell of a bank cannot follow.
    ///
    /// # Errors
    ///
    /// The cell is left as it was:
    ///
    /// - [`ShareError::AlreadyShared`] if it follows another cell already, or another thread is
    ///   sharing one of the two at this moment.
    /// - [`ShareError::Followed`] if other cells follow this one.
    /// - [`ShareError::InBank`] if this cell is in a bank.
    ///
    /// # Examples
    ///
    /// A store to either name is read through both:
    ///
    /// ```
    /// use core::sync::atomic::Ordering;
    /// use tutti_param::{Param, ShareError};
    /// use tutti_units::Hz;
    ///
    /// let filter = Param::new(Hz::new(1_000.0)).to_cell();
    /// let instrument = Param::new(Hz::new(440.0)).to_cell();
    ///
    /// instrument.share_with(&filter)?;
    /// assert_eq!(instrument.load(Ordering::Acquire), 1_000.0);
    /// instrument.store(2_000.0, Ordering::Release);
    /// assert_eq!(filter.load(Ordering::Acquire), 2_000.0);
    ///
    /// // Asking again changes nothing. A cell that others follow cannot follow.
    /// assert_eq!(instrument.share_with(&filter), Ok(()));
    /// let third = Param::new(Hz::new(0.0)).to_cell();
    /// assert_eq!(filter.share_with(&third), Err(ShareError::Followed));
    /// # Ok::<(), ShareError>(())
    /// ```
    pub fn share_with(&self, other: &ParamCell) -> Result<(), ShareError> {
        if self.root_cell().has_same_storage(other.root_cell()) {
            return Ok(());
        }
        if self.record.is_some() {
            return Err(ShareError::InBank);
        }
        // Claim this cell first: from here on, no other call can make it followed.
        if let Err(share_role) = self.storage.share_role.compare_exchange(
            ROLE_FREE,
            ROLE_FOLLOWER,
            Ordering::AcqRel,
            Ordering::Acquire,
        ) {
            return Err(match share_role {
                ROLE_FOLLOWED => ShareError::Followed,
                _ => ShareError::AlreadyShared,
            });
        }
        // Then its root: a free cell becomes followed, and can no longer follow.
        let root = match other.storage.share_role.compare_exchange(
            ROLE_FREE,
            ROLE_FOLLOWED,
            Ordering::AcqRel,
            Ordering::Acquire,
        ) {
            Ok(_) | Err(ROLE_FOLLOWED) => Some(other.clone()),
            // `other` follows, or is claimed by a call that has not set its root yet.
            Err(_) => other.storage.followed_cell().cloned(),
        };
        let Some(root) = root else {
            self.storage.share_role.store(ROLE_FREE, Ordering::Release);
            return Err(ShareError::AlreadyShared);
        };
        // The claim of `ROLE_FOLLOWER` makes this call the only one that sets it.
        let _ = self.storage.root.set(Box::new(root));
        Ok(())
    }

    /// Returns the cell whose value this one reads: the one it
    /// [follows](Self::share_with), or itself.
    ///
    /// Two cells share a value if their roots are [the same](Self::ptr_eq).
    ///
    /// ```
    /// use tutti_param::Param;
    /// use tutti_units::Hz;
    ///
    /// let filter = Param::new(Hz::new(1_000.0)).to_cell();
    /// let instrument = Param::new(Hz::new(440.0)).to_cell();
    /// assert!(instrument.root().ptr_eq(&instrument));
    ///
    /// instrument.share_with(&filter)?;
    /// assert!(instrument.root().ptr_eq(&filter));
    /// assert!(!instrument.ptr_eq(&filter)); // still two handles
    /// # Ok::<(), tutti_param::ShareError>(())
    /// ```
    #[must_use]
    pub fn root(&self) -> ParamCell {
        self.root_cell().clone()
    }

    /// Returns what the cell has now, to [store only where nobody else
    /// has](Self::store_if_unchanged).
    ///
    /// It never allocates.
    ///
    /// ```
    /// use core::sync::atomic::Ordering;
    /// use tutti_param::Param;
    /// use tutti_units::Hz;
    ///
    /// let cutoff = Param::new(Hz::new(440.0)).to_cell();
    /// let seen = cutoff.seen();
    /// assert!(cutoff.store_if_unchanged(seen, 880.0));
    /// assert_eq!(cutoff.load(Ordering::Acquire), 880.0);
    /// ```
    #[must_use]
    pub fn seen(&self) -> SeenValue {
        let root = self.root_cell();
        match &root.record {
            None => {
                let bits = root.storage.value.load(Ordering::Acquire).to_bits();
                SeenValue {
                    cell_bits: bits,
                    app_bits: bits,
                }
            }
            Some(record) => record.seen(),
        }
    }

    /// Stores `value` if nobody has stored since [`seen`](Self::seen), and returns `true` if it
    /// did.
    ///
    /// Use it to change a setting you read a while ago, such as when loading a preset, without
    /// writing over a knob that the user has turned meanwhile. It never locks or allocates.
    ///
    /// Values are compared bit for bit, so `-0.0` is not `0.0`. A store of the very number that
    /// was seen is not noticed.
    ///
    /// # Cells of a bank
    ///
    /// It returns `false` if the app has stored, or the reader has
    /// [followed](crate::ParamWrites::follow) a value, since [`seen`](Self::seen), and the cell
    /// then has what they left in it. `true` means the value is a write, which a drain gives. The
    /// reader may be given the cell after `false` too.
    ///
    /// A store that another thread makes while this call runs can be written over by it, and so
    /// can one that was not yet finished when [`seen`](Self::seen) ran. The cell may then read
    /// the stored number until the next drain, which leaves `value` in it.
    ///
    /// ```
    /// use core::sync::atomic::Ordering;
    /// use tutti_param::Param;
    /// use tutti_units::Hz;
    ///
    /// let cutoff = Param::new(Hz::new(440.0)).to_cell();
    ///
    /// let seen = cutoff.seen();
    /// cutoff.store(2_000.0, Ordering::Release); // the user turns the knob
    /// assert!(!cutoff.store_if_unchanged(seen, 880.0));
    /// assert_eq!(cutoff.load(Ordering::Acquire), 2_000.0);
    /// ```
    pub fn store_if_unchanged(&self, seen: SeenValue, value: f64) -> bool {
        let root = self.root_cell();
        match &root.record {
            None => root
                .storage
                .value
                .compare_exchange(
                    f64::from_bits(seen.cell_bits),
                    value,
                    Ordering::AcqRel,
                    Ordering::Relaxed,
                )
                .is_ok(),
            Some(record) => record.write_if_unchanged(seen, value),
        }
    }
}

impl<V: ParamValue> Param<V> {
    /// Makes this parameter share the value of `other` from now on.
    ///
    /// It is [`ParamCell::share_with`] with the unit checked by the compiler; see there for
    /// when to call it.
    ///
    /// # Errors
    ///
    /// Those of [`ParamCell::share_with`].
    ///
    /// ```
    /// use tutti_param::Param;
    /// use tutti_units::Hz;
    ///
    /// let filter = Param::new(Hz::new(1_000.0));
    /// let instrument = Param::new(Hz::new(440.0));
    ///
    /// instrument.share_with(&filter)?;
    /// instrument.store(Hz::new(2_000.0));
    /// assert_eq!(filter.load(), Hz::new(2_000.0));
    /// # Ok::<(), tutti_param::ShareError>(())
    /// ```
    pub fn share_with(&self, other: &Param<V>) -> Result<(), ShareError> {
        self.cell.share_with(&other.cell)
    }
}
