// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! The embedded files as a small read-only file system, with `vendor-chirho/` as its root.
//! workflow: next-pipeline-chirho/sources-chirho/boot-libraries-chirho

use haskelujah_cpp_chirho::{FileReaderChirho, ReadFileChirho};

use crate::embedded_chirho::EMBEDDED_CHIRHO;

/// The text of an embedded file, by its path under `vendor-chirho/`.
pub fn embedded_file_chirho(path_chirho: &str) -> Option<&'static str> {
    EMBEDDED_CHIRHO
        .binary_search_by(|(candidate_chirho, _)| (*candidate_chirho).cmp(path_chirho))
        .ok()
        .map(|index_chirho| EMBEDDED_CHIRHO[index_chirho].1)
}

/// Every embedded file, as its path under `vendor-chirho/` and its text, sorted by the
/// bytes of the path.
pub fn embedded_files_chirho() -> impl Iterator<Item = (&'static str, &'static str)> {
    EMBEDDED_CHIRHO.iter().copied()
}

/// The embedded files in a directory and below it, with their whole paths.
pub fn embedded_below_chirho(
    directory_chirho: &str,
) -> impl Iterator<Item = (&'static str, &'static str)> + use<> {
    let prefix_chirho = format!("{directory_chirho}/");
    let start_chirho =
        EMBEDDED_CHIRHO.partition_point(|(path_chirho, _)| *path_chirho < prefix_chirho.as_str());
    // Sorted by bytes, the paths that start with the prefix stand together.
    EMBEDDED_CHIRHO[start_chirho..]
        .iter()
        .copied()
        .take_while(move |(path_chirho, _)| path_chirho.starts_with(&prefix_chirho))
}

/// Follows the `.` and `..` of a path under `vendor-chirho/`. A `..` leaves a directory
/// only if that directory is there, as a file system would have it.
fn resolve_chirho(path_chirho: &str) -> Option<String> {
    let mut parts_chirho: Vec<&str> = Vec::new();
    for part_chirho in path_chirho.split('/') {
        match part_chirho {
            "" | "." => {}
            ".." => {
                embedded_below_chirho(&parts_chirho.join("/")).next()?;
                parts_chirho.pop()?;
            }
            _ => parts_chirho.push(part_chirho),
        }
    }
    Some(parts_chirho.join("/"))
}

/// Reads embedded files under the names a preprocessor run gives them. A relative path is
/// taken from `root_chirho`, the directory under `vendor-chirho/` that stands for the one
/// the run was started in. A path that starts with a slash is taken from `vendor-chirho/`
/// itself, so `/ghc-9.14.1/rts/include` names a directory of headers on every machine.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EmbeddedReaderChirho {
    pub root_chirho: &'static str,
}

impl FileReaderChirho for EmbeddedReaderChirho {
    fn read_chirho(&self, path_chirho: &str) -> Option<ReadFileChirho> {
        let full_chirho = match path_chirho.strip_prefix('/') {
            Some(from_vendor_chirho) => resolve_chirho(from_vendor_chirho)?,
            None => resolve_chirho(&format!("{}/{path_chirho}", self.root_chirho))?,
        };
        let text_chirho = embedded_file_chirho(&full_chirho)?;
        Some(ReadFileChirho {
            identity_chirho: format!("/{full_chirho}"),
            text_chirho: text_chirho.to_owned(),
        })
    }
}
