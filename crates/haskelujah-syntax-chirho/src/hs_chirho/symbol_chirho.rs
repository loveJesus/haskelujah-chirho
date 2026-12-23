// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Interned text: GHC's `FastString` (`compiler/GHC/Data/FastString.hs`).
//!
//! A symbol is one pointer. Equal texts give the same pointer, so symbols compare without
//! looking at their text, and reading the text takes no lock. The table lives as long as
//! the process and holds each distinct text once.

use std::cmp::Ordering;
use std::collections::HashMap;
use std::fmt;
use std::hash::{Hash, Hasher};
use std::ops::Deref;
use std::sync::{LazyLock, Mutex, PoisonError};

struct SymbolDataChirho {
    /// Counts the symbols in the order they were first seen.
    id_chirho: u32,
    text_chirho: &'static str,
}

/// A text seen once by the table. Ordered by its text, as GHC's `lexicalCompareFS`.
#[derive(Clone, Copy)]
pub struct SymbolChirho(&'static SymbolDataChirho);

type TableChirho = HashMap<&'static str, SymbolChirho>;

static TABLE_CHIRHO: LazyLock<Mutex<TableChirho>> = LazyLock::new(Mutex::default);

impl SymbolChirho {
    pub fn new_chirho(text_chirho: &str) -> Self {
        // The table stays whole when another thread panicked: every entry is complete
        // before it is put in.
        let mut table_chirho = TABLE_CHIRHO.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(symbol_chirho) = table_chirho.get(text_chirho) {
            return *symbol_chirho;
        }
        let kept_chirho: &'static str = Box::leak(text_chirho.into());
        let symbol_chirho = Self(Box::leak(Box::new(SymbolDataChirho {
            id_chirho: u32::try_from(table_chirho.len()).unwrap_or(u32::MAX),
            text_chirho: kept_chirho,
        })));
        table_chirho.insert(kept_chirho, symbol_chirho);
        symbol_chirho
    }

    pub fn text_chirho(self) -> &'static str {
        self.0.text_chirho
    }
}

impl Deref for SymbolChirho {
    type Target = str;

    fn deref(&self) -> &str {
        self.0.text_chirho
    }
}

impl PartialEq for SymbolChirho {
    fn eq(&self, other_chirho: &Self) -> bool {
        std::ptr::eq(self.0, other_chirho.0)
    }
}

impl Eq for SymbolChirho {}

impl Hash for SymbolChirho {
    fn hash<H: Hasher>(&self, state_chirho: &mut H) {
        self.0.id_chirho.hash(state_chirho);
    }
}

impl Ord for SymbolChirho {
    fn cmp(&self, other_chirho: &Self) -> Ordering {
        if self == other_chirho {
            return Ordering::Equal;
        }
        self.0.text_chirho.cmp(other_chirho.0.text_chirho)
    }
}

impl PartialOrd for SymbolChirho {
    fn partial_cmp(&self, other_chirho: &Self) -> Option<Ordering> {
        Some(self.cmp(other_chirho))
    }
}

impl From<&str> for SymbolChirho {
    fn from(text_chirho: &str) -> Self {
        Self::new_chirho(text_chirho)
    }
}

impl fmt::Display for SymbolChirho {
    fn fmt(&self, f_chirho: &mut fmt::Formatter<'_>) -> fmt::Result {
        f_chirho.write_str(self.0.text_chirho)
    }
}

impl fmt::Debug for SymbolChirho {
    fn fmt(&self, f_chirho: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(self.0.text_chirho, f_chirho)
    }
}
