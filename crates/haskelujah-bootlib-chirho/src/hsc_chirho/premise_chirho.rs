// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! What typing mode takes as given about the C side of hsc2hs: the headers its C program
//! includes that are not embedded, and the names its conditions may test.
//!
//! hsc2hs's C program includes system headers and GHC's runtime headers, and its C
//! compiler defines macros of its own. None of those is read here. Each such header gets
//! a stand-in instead, and a condition may only test a name whose state on the target is
//! known: from the command line, from the configure headers GHC's build generates for the
//! target, or as one of the names measured in the real header of every stand-in. A
//! condition that tests any other name is refused before anything is run, so no branch is
//! ever taken on a guess. `reference-chirho/hsc2hs_chirho.py` measures the real headers
//! with the target's C compiler and SDK, and a test holds the stand-ins to its results:
//! each makes exactly the changes its real header makes to the names conditions test.
//! workflow: next-pipeline-chirho/sources-chirho/hsc2hs-chirho

use std::cell::RefCell;
use std::collections::BTreeSet;

use haskelujah_cpp_chirho::{IncludeResolverChirho, IncludedFileChirho, SearchPathChirho};

use crate::embedded_below_chirho;

/// What typing mode takes as given for one target beyond the embedded files.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct HscPremisesChirho {
    /// The target these are for, as [`crate::BootProfileChirho::name_chirho`] names it.
    pub(crate) target_name_chirho: &'static str,
    /// The system headers a run may include, each with the text it reads for one: what
    /// the real header changes of the names conditions test, and nothing else.
    pub(crate) system_headers_chirho: &'static [(&'static str, &'static str)],
    /// System headers the target does not have. hsc2hs's C compiler stops at one.
    pub(crate) absent_headers_chirho: &'static [&'static str],
    /// The names conditions test, of the `.hsc` files and of the configure headers, that
    /// neither the command line nor a configure header settles. The C compiler defines
    /// none of them by itself, and their definition was measured in every header that is
    /// not embedded: the system headers above and GHC's runtime headers. A condition may
    /// test these.
    pub(crate) fact_names_chirho: &'static [&'static str],
}

impl HscPremisesChirho {
    /// 64-bit ARM macOS, measured with Apple clang 21.0.0 and the macOS 27.2 SDK. The
    /// SDK's `sys/event.h` has no `NOTE_EOF`; the last four are Windows headers.
    pub(crate) const AARCH64_APPLE_DARWIN_CHIRHO: Self = Self {
        target_name_chirho: "aarch64-apple-darwin",
        system_headers_chirho: &[
            ("fcntl.h", ""),
            ("poll.h", ""),
            ("stdint.h", ""),
            ("sys/event.h", ""),
            ("sys/file.h", ""),
            ("sys/resource.h", ""),
            ("sys/sysctl.h", ""),
            ("sys/time.h", ""),
            ("sys/times.h", ""),
            ("sys/types.h", ""),
            ("time.h", ""),
            (
                "unistd.h",
                "#define _POSIX_CPUTIME (-1)\n#define _POSIX_TIMERS (-1)\n",
            ),
        ],
        absent_headers_chirho: &["ntstatus.h", "sys/epoll.h", "windows.h", "winnt.h"],
        fact_names_chirho: &[
            "DEBUG",
            "DEBUG_TRACE",
            "NOTE_EOF",
            "_POSIX_CPUTIME",
            "_POSIX_TIMERS",
            "__BIG_ENDIAN__",
        ],
    };

    /// The premises for a target, when there are any.
    pub(crate) fn for_target_chirho(target_name_chirho: &str) -> Option<&'static Self> {
        [&Self::AARCH64_APPLE_DARWIN_CHIRHO]
            .into_iter()
            .find(|premises_chirho| premises_chirho.target_name_chirho == target_name_chirho)
    }
}

/// GHC's runtime headers that the embedded files lack, each with the text a run reads for
/// it: what the real header includes of the generated configuration, since none of them
/// changes a name conditions test beyond it. `ghcconfig.h` is two lines that include the
/// two generated headers; `Rts.h` and `HsFFI.h` include it first. The other three include
/// no generated header.
pub(crate) const RUNTIME_HEADERS_CHIRHO: &[(&str, &str)] = &[
    ("DerivedConstants.h", ""),
    ("HsFFI.h", "#include \"ghcconfig.h\"\n"),
    ("Rts.h", "#include \"ghcconfig.h\"\n"),
    (
        "ghcconfig.h",
        "#include \"ghcautoconf.h\"\n#include \"ghcplatform.h\"\n",
    ),
    ("rts/Flags.h", ""),
    ("rts/Libdw.h", ""),
];

/// Where stand-ins are, by name. No embedded file is under it.
const STAND_IN_ROOT_CHIRHO: &str = "/hsc2hs-stand-in-chirho";

/// Finds what an `#include` of the C program names: an embedded header as the C compiler
/// would find it, else a stand-in. A header that is neither is remembered, so that the
/// run's "not found" can be told apart from a header the target lacks.
pub(super) struct ResolverChirho<'a> {
    pub(super) search_chirho: SearchPathChirho<'a>,
    /// The name of the C program itself.
    pub(super) program_name_chirho: &'a str,
    pub(super) premises_chirho: &'a HscPremisesChirho,
    pub(super) unknown_chirho: RefCell<Option<String>>,
}

impl ResolverChirho<'_> {
    fn stand_in_chirho(
        kind_chirho: &str,
        name_chirho: &str,
        text_chirho: &str,
    ) -> IncludedFileChirho {
        let path_chirho = format!("{STAND_IN_ROOT_CHIRHO}/{kind_chirho}/{name_chirho}");
        IncludedFileChirho {
            name_chirho: path_chirho.clone(),
            identity_chirho: path_chirho,
            text_chirho: text_chirho.to_owned(),
        }
    }
}

impl IncludeResolverChirho for ResolverChirho<'_> {
    // workflow: next-pipeline-chirho/sources-chirho/hsc2hs-chirho (finding a header)
    fn resolve_chirho(
        &self,
        name_chirho: &str,
        angled_chirho: bool,
        includer_chirho: &str,
    ) -> Option<IncludedFileChirho> {
        // hsc2hs writes its C program into the build directory, which holds no header,
        // so a quoted name in the program itself is searched for as an angled one.
        let angled_chirho = angled_chirho || includer_chirho == self.program_name_chirho;
        if let Some(found_chirho) =
            self.search_chirho
                .resolve_chirho(name_chirho, angled_chirho, includer_chirho)
        {
            return Some(found_chirho);
        }
        let find_chirho = |headers_chirho: &[(&str, &'static str)]| {
            headers_chirho
                .iter()
                .find(|(header_chirho, _)| *header_chirho == name_chirho)
                .map(|(_, text_chirho)| *text_chirho)
        };
        if let Some(text_chirho) = find_chirho(RUNTIME_HEADERS_CHIRHO) {
            return Some(Self::stand_in_chirho("runtime", name_chirho, text_chirho));
        }
        if let Some(text_chirho) = find_chirho(self.premises_chirho.system_headers_chirho) {
            return Some(Self::stand_in_chirho("system", name_chirho, text_chirho));
        }
        if !self
            .premises_chirho
            .absent_headers_chirho
            .contains(&name_chirho)
        {
            *self.unknown_chirho.borrow_mut() = Some(name_chirho.to_owned());
        }
        None
    }
}

/// The name a line of a generated configure header settles: `#define NAME` makes it
/// defined, `/* #undef NAME */` says that configure left it undefined.
fn settled_by_line_chirho(line_chirho: &str) -> Option<&str> {
    let line_chirho = line_chirho.trim();
    let rest_chirho = match line_chirho.strip_prefix("/*") {
        Some(comment_chirho) => comment_chirho
            .strip_suffix("*/")?
            .trim()
            .strip_prefix('#')?
            .trim_start()
            .strip_prefix("undef")?,
        None => line_chirho
            .strip_prefix('#')?
            .trim_start()
            .strip_prefix("define")?,
    };
    if !rest_chirho.starts_with([' ', '\t']) {
        return None;
    }
    let rest_chirho = rest_chirho.trim_start();
    let end_chirho = rest_chirho
        .find(|character_chirho: char| {
            !(character_chirho.is_ascii_alphanumeric() || character_chirho == '_')
        })
        .unwrap_or(rest_chirho.len());
    (end_chirho > 0).then(|| &rest_chirho[..end_chirho])
}

/// Every name the generated configure headers of a target settle. Those headers are run as
/// they are written, and every name their own conditionals test is settled as well, which
/// a test checks: by them, or as one of the measured names.
pub(crate) fn configured_names_chirho(generated_root_chirho: &str) -> BTreeSet<String> {
    embedded_below_chirho(generated_root_chirho)
        .filter(|(path_chirho, _)| path_chirho.ends_with(".h"))
        .flat_map(|(_, text_chirho)| text_chirho.lines())
        .filter_map(settled_by_line_chirho)
        .map(str::to_owned)
        .collect()
}

/// Whether a name is one of GHC's platform macros for the host of the code being built,
/// such as `darwin_HOST_OS` or `x86_64_HOST_ARCH`. The command line and the generated
/// `ghcplatform.h` define the target's two, and nothing defines another: a test checks
/// the headers, and the measurement the names conditions test.
pub(crate) fn is_platform_family_chirho(name_chirho: &str) -> bool {
    ["_HOST_OS", "_HOST_ARCH"].iter().any(|suffix_chirho| {
        name_chirho
            .strip_suffix(suffix_chirho)
            .is_some_and(|stem_chirho| {
                !stem_chirho.is_empty()
                    && stem_chirho.chars().all(|character_chirho| {
                        character_chirho.is_ascii_lowercase()
                            || character_chirho.is_ascii_digit()
                            || character_chirho == '_'
                    })
            })
    })
}
