// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! A value made when it is first looked at. GHC ties a class to its type constructor and
//! data constructor by laziness; here the fields that close such a knot are lazy cells.
//! workflow: next-pipeline-chirho/front-end-chirho/checker-things-chirho

use std::cell::{Cell, OnceCell};
use std::fmt;
use std::ops::Deref;

type ThunkChirho<T> = Box<dyn FnOnce() -> T>;

pub struct LazyChirho<T> {
    value_chirho: OnceCell<T>,
    thunk_chirho: Cell<Option<ThunkChirho<T>>>,
}

impl<T> LazyChirho<T> {
    pub fn new_chirho(thunk_chirho: impl FnOnce() -> T + 'static) -> Self {
        Self {
            value_chirho: OnceCell::new(),
            thunk_chirho: Cell::new(Some(Box::new(thunk_chirho))),
        }
    }

    pub fn ready_chirho(value_chirho: T) -> Self {
        Self {
            value_chirho: OnceCell::from(value_chirho),
            thunk_chirho: Cell::new(None),
        }
    }

    /// A value somebody will [fill](Self::fill_chirho) in before it is looked at.
    pub fn hole_chirho() -> Self {
        Self {
            value_chirho: OnceCell::new(),
            thunk_chirho: Cell::new(None),
        }
    }

    /// # Panics
    ///
    /// If it has a value already.
    pub fn fill_chirho(&self, value_chirho: T) {
        assert!(
            self.value_chirho.set(value_chirho).is_ok(),
            "a lazy value was filled twice"
        );
    }

    /// Says how to make the value of a [hole](Self::hole_chirho): for a thunk that mentions
    /// the thing the hole is in.
    ///
    /// # Panics
    ///
    /// If it has a value already.
    pub fn defer_chirho(&self, thunk_chirho: impl FnOnce() -> T + 'static) {
        assert!(!self.is_forced_chirho(), "a lazy value was filled twice");
        self.thunk_chirho.set(Some(Box::new(thunk_chirho)));
    }

    /// Whether looking at it does no work.
    pub fn is_forced_chirho(&self) -> bool {
        self.value_chirho.get().is_some()
    }

    #[cold]
    fn force_chirho(&self) -> &T {
        let thunk_chirho = self.thunk_chirho.take().expect(
            "a lazy value was looked at while it was being made, or before it was filled in",
        );
        let value_chirho = thunk_chirho();
        self.value_chirho.get_or_init(|| value_chirho)
    }
}

impl<T> Deref for LazyChirho<T> {
    type Target = T;

    fn deref(&self) -> &T {
        match self.value_chirho.get() {
            Some(value_chirho) => value_chirho,
            None => self.force_chirho(),
        }
    }
}

impl<T: fmt::Debug> fmt::Debug for LazyChirho<T> {
    fn fmt(&self, f_chirho: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.value_chirho.get() {
            Some(value_chirho) => value_chirho.fmt(f_chirho),
            None => f_chirho.write_str("<not looked at>"),
        }
    }
}
