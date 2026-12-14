// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! The library ladder: how far the compiler gets with each declaration of GHC's own
//! libraries, and what holds the rest back.
//!
//! GHC accepts every line of `ghc-internal`, `ghc-prim` and `base`. A declaration of theirs
//! that this compiler does not take to the top is therefore a gap in the compiler and never a
//! fault in the source. [`climb_chirho`] gives every source of the three embedded packages to
//! the stages a program goes through and records, for each top-level declaration, the level it
//! reaches and the refusal that keeps it there. No level is decided here: a level is what the
//! stage said about the declaration.
//!
//! A row that is not at the top says why. Either the compiler refuses something in the row
//! itself, or the row waits for the refusals of other rows.
//! workflow: next-pipeline-chirho/library-ladder-chirho

mod rename_chirho;
mod report_chirho;
mod sources_chirho;
mod syntax_chirho;
#[cfg(test)]
mod tests_chirho;

use std::fmt;

pub use haskelujah_bootlib_chirho::BootProfileChirho;
use haskelujah_span_chirho::FileIdChirho;

use crate::next_chirho::parse_chirho::{ReadOptionsChirho, read_source_chirho};
pub use report_chirho::BlockerChirho;
use sources_chirho::OriginChirho;
use syntax_chirho::SourceTextChirho;

/// How far the compiler gets with a declaration. Each level needs the one before it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum LevelChirho {
    /// Not read: its source is not ready for the parser, or the reader refuses something in it.
    UnreadChirho,
    /// Its syntax tree is whole and every part of it is accounted for.
    ParsedChirho,
    /// Every name in it resolves.
    RenamedChirho,
    /// Its signature or head is checked.
    TypedChirho,
    /// Its body is checked and lowered.
    CodedChirho,
}

impl LevelChirho {
    pub const ALL_CHIRHO: [Self; 5] = [
        Self::UnreadChirho,
        Self::ParsedChirho,
        Self::RenamedChirho,
        Self::TypedChirho,
        Self::CodedChirho,
    ];

    pub const fn word_chirho(self) -> &'static str {
        match self {
            Self::UnreadChirho => "unread",
            Self::ParsedChirho => "parsed",
            Self::RenamedChirho => "renamed",
            Self::TypedChirho => "typed",
            Self::CodedChirho => "coded",
        }
    }
}

/// What a row is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum RowKindChirho {
    /// A source of which nothing could be told apart.
    SourceChirho,
    /// The `module` line with its export list.
    HeaderChirho,
    ImportChirho,
    /// A value: its signature and every clause that defines it.
    ValueChirho,
    /// A data type, newtype, synonym or family.
    TypeChirho,
    ClassChirho,
    /// An instance, a standalone deriving or a family instance.
    InstanceChirho,
    FixityChirho,
    ForeignChirho,
    /// A pattern synonym.
    PatternChirho,
    /// A pragma that stands between declarations.
    PragmaChirho,
    /// A primitive, which has no source.
    PrimitiveChirho,
    /// A stretch of text the parser made nothing of.
    TextChirho,
    /// Any other declaration: `default`, a splice.
    OtherChirho,
}

impl RowKindChirho {
    pub const fn word_chirho(self) -> &'static str {
        match self {
            Self::SourceChirho => "source",
            Self::HeaderChirho => "header",
            Self::ImportChirho => "import",
            Self::ValueChirho => "value",
            Self::TypeChirho => "type",
            Self::ClassChirho => "class",
            Self::InstanceChirho => "instance",
            Self::FixityChirho => "fixity",
            Self::ForeignChirho => "foreign",
            Self::PatternChirho => "pattern",
            Self::PragmaChirho => "pragma",
            Self::PrimitiveChirho => "primitive",
            Self::TextChirho => "text",
            Self::OtherChirho => "other",
        }
    }
}

/// One declaration and how far the compiler gets with it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RowChirho {
    pub package_chirho: &'static str,
    /// The module, with `[boot]` behind it for its `.hs-boot` source.
    pub module_chirho: String,
    pub kind_chirho: RowKindChirho,
    /// The name it binds, or else the head of its text.
    pub declaration_chirho: String,
    /// The line it starts on in the text the parser was given, which is the preprocessor's
    /// output where that ran. 0 where there is no text.
    pub line_chirho: usize,
    pub level_chirho: LevelChirho,
    /// What the compiler refuses in this row, which keeps it at its level.
    pub refusals_chirho: Vec<String>,
    /// The refusals in other rows that this row waits for.
    pub waits_on_chirho: Vec<String>,
}

/// Every row of the three libraries for one target.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LadderChirho {
    /// GHC's name of the target the libraries were planned for.
    pub target_chirho: &'static str,
    pub rows_chirho: Vec<RowChirho>,
}

/// The ladder could not be made: a fault in the embedded packages or in this compiler, never
/// in a declaration.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LadderErrorChirho(pub String);

impl fmt::Display for LadderErrorChirho {
    fn fmt(&self, formatter_chirho: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter_chirho, "library ladder: {}", self.0)
    }
}

impl std::error::Error for LadderErrorChirho {}

/// The stack the stages get. The parser and the lowering recurse with the nesting of a
/// source, and the libraries nest deeper than a thread's default stack allows for.
/// The file the totals are kept in beside the workflow.
pub const SUMMARY_FILE_CHIRHO: &str = "summary-chirho.txt";

/// The file the counts of every module are kept in beside the workflow.
pub const MODULES_FILE_CHIRHO: &str = "modules-chirho.tsv";

const STACK_BYTES_CHIRHO: usize = 256 << 20;

/// Takes every declaration of `ghc-internal`, `ghc-prim` and `base` as far as the compiler
/// gets with it for `target_chirho`.
// workflow: next-pipeline-chirho/library-ladder-chirho (the whole climb)
pub fn climb_chirho(target_chirho: &BootProfileChirho) -> Result<LadderChirho, LadderErrorChirho> {
    let target_chirho = *target_chirho;
    std::thread::Builder::new()
        .name("library-ladder-chirho".into())
        .stack_size(STACK_BYTES_CHIRHO)
        .spawn(move || climb_here_chirho(&target_chirho))
        .map_err(|error_chirho| LadderErrorChirho(format!("no thread: {error_chirho}")))?
        .join()
        .map_err(|_| LadderErrorChirho("a stage panicked".into()))?
}

fn climb_here_chirho(target_chirho: &BootProfileChirho) -> Result<LadderChirho, LadderErrorChirho> {
    let no_pragmas_chirho = std::collections::BTreeSet::new();
    let mut rows_chirho = Vec::new();
    for source_chirho in sources_chirho::sources_chirho(target_chirho)? {
        let row_chirho = |kind_chirho, declaration_chirho: &str, level_chirho, refusal_chirho: String| {
            RowChirho {
                package_chirho: source_chirho.package_chirho,
                module_chirho: source_chirho.module_chirho.clone(),
                kind_chirho,
                declaration_chirho: declaration_chirho.into(),
                line_chirho: 0,
                level_chirho,
                refusals_chirho: vec![refusal_chirho],
                waits_on_chirho: Vec::new(),
            }
        };
        match &source_chirho.origin_chirho {
            OriginChirho::FileChirho(Err(reason_chirho)) => rows_chirho.push(row_chirho(
                RowKindChirho::SourceChirho,
                syntax_chirho::WHOLE_SOURCE_CHIRHO,
                LevelChirho::UnreadChirho,
                reason_chirho.clone(),
            )),
            OriginChirho::PrimitivesChirho => {
                // A primitive is its own name and nothing else until its type is checked.
                rows_chirho.extend(crate::next_chirho::generated_chirho::exports_chirho().map(
                    |(_, export_chirho)| {
                        row_chirho(
                            RowKindChirho::PrimitiveChirho,
                            export_chirho.name_chirho(),
                            LevelChirho::RenamedChirho,
                            rename_chirho::PRIMITIVE_UNCHECKED_CHIRHO.into(),
                        )
                    },
                ));
            }
            OriginChirho::FileChirho(Ok(ready_chirho)) => {
                let text_chirho = &ready_chirho.text_chirho;
                let report_chirho = read_source_chirho(
                    text_chirho,
                    FileIdChirho::SYNTHETIC_CHIRHO,
                    ReadOptionsChirho {
                        permitted_pragmas_chirho: &no_pragmas_chirho,
                        compiler_source_chirho: true,
                        header_read_chirho: true,
                        tolerant_chirho: true,
                    },
                );
                let mut placed_chirho = syntax_chirho::rows_chirho(
                    SourceTextChirho {
                        package_chirho: source_chirho.package_chirho,
                        module_chirho: &source_chirho.module_chirho,
                        text_chirho,
                    },
                    &report_chirho,
                );
                rename_chirho::rename_chirho(
                    source_chirho.package_chirho,
                    &ready_chirho.language_chirho,
                    report_chirho.read_chirho,
                    &mut placed_chirho,
                );
                if ready_chirho.hsc_typing_chirho {
                    rename_chirho::cap_typing_mode_chirho(&mut placed_chirho);
                }
                rows_chirho.extend(
                    placed_chirho
                        .into_iter()
                        .map(|placed_chirho| placed_chirho.row_chirho),
                );
            }
        }
    }
    Ok(LadderChirho {
        target_chirho: target_chirho.name_chirho,
        rows_chirho,
    })
}
