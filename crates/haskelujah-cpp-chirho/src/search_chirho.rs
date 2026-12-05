// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! clang's header search for the options GHC passes (`HeaderSearch::LookupFile` in
//! `clang/lib/Lex/HeaderSearch.cpp`): the directory of the including file for a quoted
//! name, then the `-I` directories in order. Reading a path is left to a
//! [`FileReaderChirho`], so one search serves directories on disk and files embedded in a
//! binary.
//! workflow: next-pipeline-chirho/sources-chirho/preprocessor-chirho

use std::fs;
use std::path::PathBuf;

use crate::{IncludeResolverChirho, IncludedFileChirho};

/// A file a [`FileReaderChirho`] found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReadFileChirho {
    /// See [`IncludedFileChirho::identity_chirho`].
    pub identity_chirho: String,
    pub text_chirho: String,
}

/// Reads the file at a path, or says that there is none.
pub trait FileReaderChirho {
    fn read_chirho(&self, path_chirho: &str) -> Option<ReadFileChirho>;
}

impl<F> FileReaderChirho for F
where
    F: Fn(&str) -> Option<ReadFileChirho>,
{
    fn read_chirho(&self, path_chirho: &str) -> Option<ReadFileChirho> {
        self(path_chirho)
    }
}

/// Reads files from disk. A relative path is taken from `root_chirho`, which stands for
/// the directory clang would have been started in. A file's identity is its canonical
/// path, so links and `./` detours to one file are one file. A file that is missing,
/// unreadable or not UTF-8 is not found.
///
/// This reader is for the comparison tools, which read sources of this repository. It
/// reads a file whole, however long it is, before a run can count it against
/// [`crate::LimitsChirho`]: a compiler that reads sources it was merely given needs a
/// reader that bounds its own reading and tells a file it will not read from one that
/// is missing.
#[derive(Clone, Debug)]
pub struct DiskReaderChirho {
    pub root_chirho: PathBuf,
}

impl FileReaderChirho for DiskReaderChirho {
    fn read_chirho(&self, path_chirho: &str) -> Option<ReadFileChirho> {
        let full_chirho = self.root_chirho.join(path_chirho);
        let text_chirho = fs::read_to_string(&full_chirho).ok()?;
        let identity_chirho = fs::canonicalize(&full_chirho).ok()?;
        Some(ReadFileChirho {
            identity_chirho: identity_chirho.to_string_lossy().into_owned(),
            text_chirho,
        })
    }
}

/// The include resolver for a list of `-I` directories.
///
/// A found file is named as clang names it, which is what line markers and `__FILE__`
/// show: the directory it was found through, a slash, and the name as written in the
/// directive. The directory of an including file without one in its name is `.`, and so
/// is the directory forced includes are looked up from.
#[derive(Clone, Copy)]
pub struct SearchPathChirho<'a> {
    /// The `-I` directories in command-line order, spelled as on the command line.
    pub include_directories_chirho: &'a [&'a str],
    pub reader_chirho: &'a dyn FileReaderChirho,
}

impl SearchPathChirho<'_> {
    fn read_chirho(&self, path_chirho: String) -> Option<IncludedFileChirho> {
        let found_chirho = self.reader_chirho.read_chirho(&path_chirho)?;
        Some(IncludedFileChirho {
            name_chirho: path_chirho,
            identity_chirho: found_chirho.identity_chirho,
            text_chirho: found_chirho.text_chirho,
        })
    }
}

/// The directory part of a file name as clang's file manager gives it.
fn directory_of_chirho(name_chirho: &str) -> &str {
    match name_chirho.rfind('/') {
        Some(0) => "/",
        Some(slash_chirho) => &name_chirho[..slash_chirho],
        None => ".",
    }
}

/// `llvm::sys::path::append` for a directory and a relative name.
fn join_chirho(directory_chirho: &str, name_chirho: &str) -> String {
    if directory_chirho.is_empty() {
        return name_chirho.to_owned();
    }
    if directory_chirho.ends_with('/') {
        return format!("{directory_chirho}{name_chirho}");
    }
    format!("{directory_chirho}/{name_chirho}")
}

impl IncludeResolverChirho for SearchPathChirho<'_> {
    // workflow: next-pipeline-chirho/sources-chirho/preprocessor-chirho (finding an included file)
    fn resolve_chirho(
        &self,
        name_chirho: &str,
        angled_chirho: bool,
        includer_chirho: &str,
    ) -> Option<IncludedFileChirho> {
        // An absolute name is opened as written and nothing is searched.
        if name_chirho.starts_with('/') {
            return self.read_chirho(name_chirho.to_owned());
        }
        let beside_chirho = (!angled_chirho).then(|| directory_of_chirho(includer_chirho));
        beside_chirho
            .into_iter()
            .chain(self.include_directories_chirho.iter().copied())
            .find_map(|directory_chirho| {
                self.read_chirho(join_chirho(directory_chirho, name_chirho))
            })
    }
}
