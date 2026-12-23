// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Literals: GHC's `HsLit` and `HsOverLit` (`compiler/Language/Haskell/Syntax/Lit.hs`)
//! with the numbers of `GHC/Types/SourceText.hs`.

use std::fmt;
use std::rc::Rc;

use num_bigint::BigInt;

use super::symbol_chirho::SymbolChirho;

/// The characters of a string literal. A Haskell character is any code point, surrogates
/// among them, so the text is code points and not UTF-8.
#[derive(Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct HsTextChirho(pub Rc<[u32]>);

impl HsTextChirho {
    /// The text, with the replacement character for a surrogate.
    pub fn lossy_chirho(&self) -> String {
        self.0
            .iter()
            .map(|code_chirho| char::from_u32(*code_chirho).unwrap_or('\u{fffd}'))
            .collect()
    }

    pub fn symbol_chirho(&self) -> SymbolChirho {
        SymbolChirho::new_chirho(&self.lossy_chirho())
    }
}

impl From<Vec<u32>> for HsTextChirho {
    fn from(codes_chirho: Vec<u32>) -> Self {
        Self(codes_chirho.into())
    }
}

impl From<&str> for HsTextChirho {
    fn from(text_chirho: &str) -> Self {
        Self(text_chirho.chars().map(u32::from).collect())
    }
}

impl fmt::Debug for HsTextChirho {
    fn fmt(&self, f_chirho: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&self.lossy_chirho(), f_chirho)
    }
}

/// `IL`: a whole number, with the sign that belongs to it under `NegativeLiterals`.
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct IntegralLitChirho {
    pub negative_chirho: bool,
    pub value_chirho: BigInt,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum FractionalBaseChirho {
    /// `0x1.8p3`: hexadecimal digits and a power of two.
    TwoChirho,
    /// `1.25e3`.
    TenChirho,
}

/// `FL`: `digits / b ^ places * base ^ exponent`, where `b` is the base the digits are
/// written in, ten or sixteen. The number is kept unevaluated: `1e1000000000` is small as
/// it stands here.
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct FractionalLitChirho {
    pub negative_chirho: bool,
    pub digits_chirho: BigInt,
    pub places_chirho: u32,
    pub exponent_chirho: BigInt,
    pub base_chirho: FractionalBaseChirho,
}

/// A literal whose type its form decides.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum HsLitChirho {
    HsCharChirho(u32),
    HsCharPrimChirho(u32),
    HsStringChirho(HsTextChirho),
    HsMultilineStringChirho(HsTextChirho),
    HsStringPrimChirho(Rc<[u8]>),
    HsIntPrimChirho(BigInt),
    HsWordPrimChirho(BigInt),
    HsInt8PrimChirho(BigInt),
    HsInt16PrimChirho(BigInt),
    HsInt32PrimChirho(BigInt),
    HsInt64PrimChirho(BigInt),
    HsWord8PrimChirho(BigInt),
    HsWord16PrimChirho(BigInt),
    HsWord32PrimChirho(BigInt),
    HsWord64PrimChirho(BigInt),
    HsFloatPrimChirho(FractionalLitChirho),
    HsDoublePrimChirho(FractionalLitChirho),
}

/// A literal a class gives its meaning.
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub enum OverLitValChirho {
    HsIntegralChirho(IntegralLitChirho),
    HsFractionalChirho(FractionalLitChirho),
    HsIsStringChirho(HsTextChirho),
}

/// A literal in a type.
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub enum HsTyLitChirho {
    HsNumTyChirho(BigInt),
    HsStrTyChirho(HsTextChirho),
    HsCharTyChirho(u32),
}
