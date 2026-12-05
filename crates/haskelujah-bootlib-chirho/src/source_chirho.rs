// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! One source of an embedded package from its text to what the parser is given: the flags
//! it is compiled with and, when they turn the CPP extension on, the preprocessor's
//! output in place of its text. The steps and their order are those of
//! `preprocessPipeline` in GHC's `compiler/GHC/Driver/Pipeline.hs`.
//! workflow: next-pipeline-chirho/sources-chirho/boot-libraries-chirho

use std::borrow::Cow;
use std::fmt;

use haskelujah_cpp_chirho::{CppErrorChirho, FileReaderChirho};
use haskelujah_flags_chirho::{
    FlagErrorChirho, FlagErrorKindChirho, HeaderOptionChirho, SessionChirho,
    byte_order_mark_length_chirho, header_options_chirho,
};

use crate::package_chirho::{BootLibraryChirho, SourceKindChirho, SourceOptionsChirho};

/// Why a source could not be made ready for the parser.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SourceErrorChirho {
    /// The source is a `.hsc` file. `hsc2hs` has to turn it into Haskell before a line
    /// of it is read as Haskell, and this compiler has no such step yet. GHC does not
    /// read such a file either: Cabal gives it the Haskell `hsc2hs` wrote. Nothing of
    /// the file was read.
    NeedsHsc2hsChirho,
    /// The name ends as no source read here does: this entry reads `.hs` and `.hs-boot`
    /// files. GHC reads more kinds, a literate `.lhs` and a signature `.hsig` among
    /// them. Nothing of the file was read.
    UnsupportedKindChirho,
    /// The flags of the source as it is written. A place is in the source's text.
    FlagsChirho(FlagErrorChirho),
    /// The preprocessor run.
    PreprocessorChirho(CppErrorChirho),
    /// The flags in the preprocessor's output, which are the ones the source is compiled
    /// with. A place is in that output.
    OutputFlagsChirho(FlagErrorChirho),
}

impl fmt::Display for SourceErrorChirho {
    fn fmt(&self, formatter_chirho: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NeedsHsc2hsChirho => formatter_chirho.write_str(
                "a .hsc source needs hsc2hs first, which this compiler does not have yet",
            ),
            Self::UnsupportedKindChirho => formatter_chirho
                .write_str("only .hs and .hs-boot sources are read by this compiler yet"),
            Self::FlagsChirho(error_chirho) => write!(formatter_chirho, "{error_chirho}"),
            Self::PreprocessorChirho(error_chirho) => write!(formatter_chirho, "{error_chirho}"),
            Self::OutputFlagsChirho(error_chirho) => {
                write!(formatter_chirho, "after preprocessing: {error_chirho}")
            }
        }
    }
}

impl std::error::Error for SourceErrorChirho {}

/// A source as the parser is given it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReadySourceChirho<'a> {
    /// The flags the source is compiled with: its package's, then those of the header
    /// the text below starts with.
    pub session_chirho: SessionChirho,
    /// The preprocessor's output for the source, or else the source's own text behind a
    /// byte order mark: what GHC's parser reads either way.
    pub text_chirho: Cow<'a, str>,
    /// How many bytes of the source as written come before `text_chirho` when the
    /// preprocessor did not run: the length of a byte order mark, or zero. A place in
    /// `text_chirho` is that many bytes further on in the file. Zero after the
    /// preprocessor, whose output names the file's lines itself.
    pub dropped_prefix_chirho: usize,
    /// Whether the preprocessor ran. The flags above can say otherwise: they are read
    /// from its output, where a pragma can stand that the source's own header did not
    /// show.
    pub preprocessed_chirho: bool,
}

/// The flags of a text's header on top of the ones given.
pub(crate) fn with_header_chirho(
    session_chirho: &SessionChirho,
    text_chirho: &str,
) -> Result<SessionChirho, FlagErrorChirho> {
    with_options_chirho(session_chirho, &header_options_chirho(text_chirho)?)
}

/// The option words of a header on top of the flags given.
fn with_options_chirho(
    session_chirho: &SessionChirho,
    options_chirho: &[HeaderOptionChirho],
) -> Result<SessionChirho, FlagErrorChirho> {
    let mut session_chirho = session_chirho.clone();
    session_chirho.apply_header_chirho(options_chirho)?;
    Ok(session_chirho)
}

impl BootLibraryChirho {
    /// The flags every source of the package is compiled with before its own header:
    /// `first_chirho`, then the language, the extensions and the `ghc-options` of the
    /// package's cabal file, which is the order Cabal gives them to GHC in.
    ///
    /// The package's `cpp-options` and include directories are not among them:
    /// [`Self::preprocess_chirho`] adds those to each run itself.
    // workflow: next-pipeline-chirho/sources-chirho/boot-libraries-chirho (a package's flags)
    pub fn session_chirho(&self, first_chirho: &[&str]) -> Result<SessionChirho, FlagErrorChirho> {
        let library_chirho = &self.library_chirho;
        let extensions_chirho: Vec<String> = library_chirho
            .default_language_chirho
            .iter()
            .chain(&library_chirho.default_extensions_chirho)
            .map(|name_chirho| format!("-X{name_chirho}"))
            .collect();
        let own_chirho: Vec<&str> = extensions_chirho
            .iter()
            .chain(&library_chirho.ghc_options_chirho)
            .map(String::as_str)
            .collect();
        let mut session_chirho = SessionChirho::default();
        session_chirho.apply_command_line_chirho(first_chirho)?;
        session_chirho.apply_command_line_chirho(&own_chirho)?;
        Ok(session_chirho)
    }

    /// Makes a source of this package ready for the parser as GHC 9.14.1 does, with every
    /// header read from the embedded files. `name_chirho` is the source's path in the
    /// package, as in [`crate::ModuleSourceChirho::path_chirho`], `text_chirho` the whole
    /// file as it is stored, and `session_chirho` the flags of [`Self::session_chirho`].
    ///
    /// The end of the name says what kind of source it is. A `.hsc` file is refused with
    /// [`SourceErrorChirho::NeedsHsc2hsChirho`] before anything of it is read.
    pub fn ready_chirho<'a>(
        &self,
        name_chirho: &str,
        text_chirho: &'a str,
        session_chirho: &SessionChirho,
    ) -> Result<ReadySourceChirho<'a>, SourceErrorChirho> {
        self.ready_with_chirho(
            name_chirho,
            text_chirho,
            session_chirho,
            &self.reader_chirho(),
        )
    }

    /// [`Self::ready_chirho`] with the files read through `reader_chirho`.
    ///
    /// The header of the source as written says whether the preprocessor runs, with
    /// which words of its own, and whether assertions are ignored in that run. The flags
    /// the source is then compiled with are read from the run's output, and a fault in
    /// either of GHC's two readings of that output ends the compilation.
    // workflow: next-pipeline-chirho/sources-chirho/boot-libraries-chirho (making a source ready)
    pub fn ready_with_chirho<'a>(
        &self,
        name_chirho: &str,
        text_chirho: &'a str,
        session_chirho: &SessionChirho,
        reader_chirho: &dyn FileReaderChirho,
    ) -> Result<ReadySourceChirho<'a>, SourceErrorChirho> {
        // A `.hsc` file often has a Haskell header and preprocessor lines of its own. Its
        // kind is settled first, so that none of it is taken for Haskell.
        match SourceKindChirho::of_path_chirho(name_chirho) {
            Some(SourceKindChirho::HaskellChirho | SourceKindChirho::BootChirho) => {}
            Some(SourceKindChirho::HscChirho) => return Err(SourceErrorChirho::NeedsHsc2hsChirho),
            None => return Err(SourceErrorChirho::UnsupportedKindChirho),
        }
        let written_chirho = with_header_chirho(session_chirho, text_chirho)
            .map_err(SourceErrorChirho::FlagsChirho)?;
        if !written_chirho.cpp_chirho {
            // GHC's parser starts behind a byte order mark, as its header reader does.
            let dropped_prefix_chirho = byte_order_mark_length_chirho(text_chirho);
            return Ok(ReadySourceChirho {
                session_chirho: written_chirho,
                text_chirho: Cow::Borrowed(&text_chirho[dropped_prefix_chirho..]),
                dropped_prefix_chirho,
                preprocessed_chirho: false,
            });
        }
        // GHC puts the directories of a source's own `-I` flags between its package's and
        // those of the packages it depends on. The plan keeps the two as one list, so
        // there is no place for them yet.
        if !written_chirho.include_directories_chirho.is_empty() {
            return Err(SourceErrorChirho::FlagsChirho(FlagErrorChirho {
                span_chirho: None,
                kind_chirho: FlagErrorKindChirho::UnsupportedChirho,
                message_chirho: "an -I flag for a source of an embedded package is not placed yet"
                    .to_owned(),
            }));
        }
        // clang drops a byte order mark at the start of a file itself, so the run is
        // given the file as it is stored.
        let output_chirho = {
            let words_chirho: Vec<&str> = written_chirho
                .preprocessor_words_chirho
                .iter()
                .map(String::as_str)
                .collect();
            self.preprocess_with_chirho(
                name_chirho,
                text_chirho,
                &SourceOptionsChirho {
                    cpp_options_chirho: &words_chirho,
                    ignore_asserts_chirho: written_chirho.ignore_asserts_chirho,
                },
                reader_chirho,
            )
            .map_err(SourceErrorChirho::PreprocessorChirho)?
        };
        // GHC sets the output's flags twice. First on the written header's flags: it
        // keeps nothing of that result, but a fault in it ends the compilation, and a
        // Safe Haskell mode that a macro rewrote is one. Then on the flags it started
        // from, so that no flag of the header is applied a second time.
        let options_chirho =
            header_options_chirho(&output_chirho).map_err(SourceErrorChirho::OutputFlagsChirho)?;
        with_options_chirho(&written_chirho, &options_chirho)
            .map_err(SourceErrorChirho::OutputFlagsChirho)?;
        let session_chirho = with_options_chirho(session_chirho, &options_chirho)
            .map_err(SourceErrorChirho::OutputFlagsChirho)?;
        Ok(ReadySourceChirho {
            session_chirho,
            text_chirho: Cow::Owned(output_chirho),
            dropped_prefix_chirho: 0,
            preprocessed_chirho: true,
        })
    }
}
