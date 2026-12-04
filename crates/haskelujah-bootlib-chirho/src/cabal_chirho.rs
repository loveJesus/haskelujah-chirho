// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! The library a cabal file describes for one target and one choice of flags.
//!
//! This reads what the cabal files of GHC's own libraries use, not all of Cabal: one
//! unnamed `Library` written by indentation, `Flag` sections, and `if`, `elif` and `else`
//! over `flag`, `os` and `arch`. Anything else is an error and never skipped, a field
//! name included: a field this reader does not know could change what is built.
//!
//! The values come out in the order Cabal's own flattening gives them
//! (`simplifyCondTree`): a section's own fields first, wherever they are written, then
//! what each chosen branch adds, in the order of the branches.
//! workflow: next-pipeline-chirho/sources-chirho/boot-libraries-chirho

mod condition_chirho;
mod layout_chirho;

use std::fmt;

use self::condition_chirho::{TestsChirho, holds_chirho};
use self::layout_chirho::{FieldChirho, NodeChirho, SectionChirho};

/// The `cabal-version` values whose layout and field rules this reader follows.
const SPEC_VERSIONS_CHIRHO: [&str; 2] = ["2.2", "3.0"];

/// Fields of a package that say nothing about what the compiler builds.
const PACKAGE_FIELDS_NOT_USED_CHIRHO: [&str; 16] = [
    "author",
    "bug-reports",
    "build-type",
    "category",
    "copyright",
    "description",
    "extra-doc-files",
    "extra-source-files",
    "extra-tmp-files",
    "homepage",
    "license",
    "license-file",
    "maintainer",
    "stability",
    "synopsis",
    "tested-with",
];

/// Fields of a library that only a C compiler or a linker reads.
const LIBRARY_FIELDS_NOT_USED_CHIRHO: [&str; 7] = [
    "cc-options",
    "extra-lib-dirs",
    "extra-libraries",
    "frameworks",
    "includes",
    "install-includes",
    "ld-options",
];

/// Why a cabal file could not be evaluated.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CabalErrorChirho {
    /// The line the error is about, counted from 1. Zero when it is about no single line.
    pub line_chirho: u32,
    pub message_chirho: String,
}

impl fmt::Display for CabalErrorChirho {
    fn fmt(&self, formatter_chirho: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter_chirho,
            "line {}: {}",
            self.line_chirho, self.message_chirho
        )
    }
}

impl std::error::Error for CabalErrorChirho {}

fn error_chirho(line_chirho: u32, message_chirho: impl Into<String>) -> CabalErrorChirho {
    CabalErrorChirho {
        line_chirho,
        message_chirho: message_chirho.into(),
    }
}

/// What a cabal file is evaluated for.
#[derive(Clone, Copy, Debug)]
pub struct CabalEnvironmentChirho<'a> {
    /// The operating system and the architecture of the target, by any name Cabal knows
    /// them by.
    pub os_chirho: &'a str,
    pub arch_chirho: &'a str,
    /// Flags set by hand. Every other flag has the default its `Flag` section gives.
    pub flags_chirho: &'a [(&'a str, bool)],
    /// What stands in for `@NAME@` in a cabal file that GHC's `configure` fills in.
    pub substitutions_chirho: &'a [(&'a str, &'a str)],
}

/// The versions a `build-depends` entry admits.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum VersionRangeChirho {
    /// No constraint is written.
    AnyChirho,
    /// `== 1.0.*`: every version that starts with these numbers.
    WithinChirho(Vec<u32>),
    /// `== 1.0.3`.
    ExactlyChirho(Vec<u32>),
}

impl VersionRangeChirho {
    pub fn admits_chirho(&self, version_chirho: &[u32]) -> bool {
        match self {
            Self::AnyChirho => true,
            Self::WithinChirho(prefix_chirho) => version_chirho.starts_with(prefix_chirho),
            Self::ExactlyChirho(exact_chirho) => version_chirho == exact_chirho.as_slice(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DependencyChirho {
    pub name_chirho: String,
    pub range_chirho: VersionRangeChirho,
}

/// A module of another package that this one offers under a name of its own.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReexportChirho {
    /// The module as its own package names it.
    pub original_chirho: String,
    /// The name it is offered under.
    pub name_chirho: String,
}

/// A package's library as one target builds it. Every list is in Cabal's order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LibraryChirho {
    pub name_chirho: String,
    /// The numbers of the version, most significant first.
    pub version_chirho: Vec<u32>,
    /// False when the file says the library cannot be built this way, as ghc-internal
    /// does for a choice of flags that names no bignum backend, or two.
    pub buildable_chirho: bool,
    pub exposed_modules_chirho: Vec<String>,
    pub other_modules_chirho: Vec<String>,
    /// The modules among the two lists above that the build writes itself.
    pub autogen_modules_chirho: Vec<String>,
    pub reexported_modules_chirho: Vec<ReexportChirho>,
    pub default_language_chirho: Option<String>,
    pub default_extensions_chirho: Vec<String>,
    pub other_extensions_chirho: Vec<String>,
    pub build_depends_chirho: Vec<DependencyChirho>,
    /// Words for the preprocessor, such as `-DBIGNUM_NATIVE`.
    pub cpp_options_chirho: Vec<String>,
    pub ghc_options_chirho: Vec<String>,
    /// Relative to the package's directory, as the next three are.
    pub include_dirs_chirho: Vec<String>,
    /// Never empty: a file that names none has `.`, as in Cabal.
    pub hs_source_dirs_chirho: Vec<String>,
    pub c_sources_chirho: Vec<String>,
    pub cmm_sources_chirho: Vec<String>,
    pub js_sources_chirho: Vec<String>,
}

/// A value this reader takes apart must not hold what it cannot take apart: a quoted
/// word, or a placeholder nothing was substituted for.
fn plain_chirho<'a>(
    word_chirho: &'a str,
    field_chirho: &FieldChirho<'_>,
) -> Result<&'a str, CabalErrorChirho> {
    if word_chirho.contains('"') {
        return Err(error_chirho(
            field_chirho.line_chirho,
            format!(
                "a quoted word in {} is not supported",
                field_chirho.name_chirho
            ),
        ));
    }
    if word_chirho.contains('@') {
        return Err(error_chirho(
            field_chirho.line_chirho,
            format!(
                "{word_chirho} in {} is a placeholder nothing fills in",
                field_chirho.name_chirho
            ),
        ));
    }
    Ok(word_chirho)
}

/// The words of a field whose value is cut at spaces only, as compiler options are.
fn words_chirho(
    field_chirho: &FieldChirho<'_>,
    into_chirho: &mut Vec<String>,
) -> Result<(), CabalErrorChirho> {
    for line_chirho in &field_chirho.values_chirho {
        for word_chirho in line_chirho.split_whitespace() {
            into_chirho.push(plain_chirho(word_chirho, field_chirho)?.to_owned());
        }
    }
    Ok(())
}

/// The items of a field whose value is a list with spaces or commas between its items.
fn items_chirho(
    field_chirho: &FieldChirho<'_>,
    into_chirho: &mut Vec<String>,
) -> Result<(), CabalErrorChirho> {
    for line_chirho in &field_chirho.values_chirho {
        for item_chirho in line_chirho
            .split([' ', ','])
            .filter(|item_chirho| !item_chirho.is_empty())
        {
            into_chirho.push(plain_chirho(item_chirho, field_chirho)?.to_owned());
        }
    }
    Ok(())
}

fn is_module_name_chirho(name_chirho: &str) -> bool {
    name_chirho.split('.').all(|part_chirho| {
        part_chirho.starts_with(|first_chirho: char| first_chirho.is_ascii_uppercase())
            && part_chirho.chars().all(|character_chirho| {
                character_chirho.is_ascii_alphanumeric()
                    || character_chirho == '_'
                    || character_chirho == '\''
            })
    })
}

fn module_name_chirho(
    name_chirho: &str,
    field_chirho: &FieldChirho<'_>,
) -> Result<String, CabalErrorChirho> {
    if !is_module_name_chirho(name_chirho) {
        return Err(error_chirho(
            field_chirho.line_chirho,
            format!(
                "{name_chirho} in {} is not a module name",
                field_chirho.name_chirho
            ),
        ));
    }
    Ok(name_chirho.to_owned())
}

fn modules_chirho(
    field_chirho: &FieldChirho<'_>,
    into_chirho: &mut Vec<String>,
) -> Result<(), CabalErrorChirho> {
    let mut names_chirho = Vec::new();
    items_chirho(field_chirho, &mut names_chirho)?;
    for name_chirho in names_chirho {
        into_chirho.push(module_name_chirho(&name_chirho, field_chirho)?);
    }
    Ok(())
}

/// The one line of a field that has exactly one.
fn single_chirho<'a>(field_chirho: &FieldChirho<'a>) -> Result<&'a str, CabalErrorChirho> {
    match field_chirho.values_chirho.as_slice() {
        &[value_chirho] => plain_chirho(value_chirho, field_chirho),
        _ => Err(error_chirho(
            field_chirho.line_chirho,
            format!("{} needs one value on one line", field_chirho.name_chirho),
        )),
    }
}

fn boolean_chirho(field_chirho: &FieldChirho<'_>) -> Result<bool, CabalErrorChirho> {
    let value_chirho = single_chirho(field_chirho)?;
    match value_chirho.to_ascii_lowercase().as_str() {
        "true" => Ok(true),
        "false" => Ok(false),
        _ => Err(error_chirho(
            field_chirho.line_chirho,
            format!(
                "{} is {value_chirho}, neither True nor False",
                field_chirho.name_chirho
            ),
        )),
    }
}

fn version_chirho(text_chirho: &str, line_chirho: u32) -> Result<Vec<u32>, CabalErrorChirho> {
    text_chirho
        .split('.')
        .map(str::parse)
        .collect::<Result<Vec<u32>, _>>()
        .map_err(|_| error_chirho(line_chirho, format!("{text_chirho} is not a version")))
}

/// The items of a field's value that are set apart by commas alone.
fn comma_items_chirho(field_chirho: &FieldChirho<'_>) -> Vec<String> {
    field_chirho
        .values_chirho
        .join(" ")
        .split(',')
        .map(str::trim)
        .filter(|item_chirho| !item_chirho.is_empty())
        .map(str::to_owned)
        .collect()
}

fn dependencies_chirho(
    field_chirho: &FieldChirho<'_>,
    into_chirho: &mut Vec<DependencyChirho>,
) -> Result<(), CabalErrorChirho> {
    for item_chirho in comma_items_chirho(field_chirho) {
        let item_chirho = plain_chirho(&item_chirho, field_chirho)?;
        let name_length_chirho = item_chirho
            .find(|character_chirho: char| {
                !(character_chirho.is_ascii_alphanumeric() || character_chirho == '-')
            })
            .unwrap_or(item_chirho.len());
        let (name_chirho, range_chirho) = item_chirho.split_at(name_length_chirho);
        let range_chirho = range_chirho.trim();
        let unsupported_chirho = || {
            error_chirho(
                field_chirho.line_chirho,
                format!("the dependency {item_chirho} is written in a way that is not supported"),
            )
        };
        if name_chirho.is_empty() {
            return Err(unsupported_chirho());
        }
        let range_chirho = if range_chirho.is_empty() {
            VersionRangeChirho::AnyChirho
        } else {
            let version_text_chirho = range_chirho
                .strip_prefix("==")
                .ok_or_else(unsupported_chirho)?
                .trim();
            let numbers_chirho = |text_chirho: &str| {
                version_chirho(text_chirho, field_chirho.line_chirho)
                    .map_err(|_| unsupported_chirho())
            };
            match version_text_chirho.strip_suffix(".*") {
                Some(prefix_chirho) => {
                    VersionRangeChirho::WithinChirho(numbers_chirho(prefix_chirho)?)
                }
                None => VersionRangeChirho::ExactlyChirho(numbers_chirho(version_text_chirho)?),
            }
        };
        into_chirho.push(DependencyChirho {
            name_chirho: name_chirho.to_owned(),
            range_chirho,
        });
    }
    Ok(())
}

fn reexports_chirho(
    field_chirho: &FieldChirho<'_>,
    into_chirho: &mut Vec<ReexportChirho>,
) -> Result<(), CabalErrorChirho> {
    for item_chirho in comma_items_chirho(field_chirho) {
        let words_chirho: Vec<&str> = item_chirho.split_whitespace().collect();
        let (original_chirho, name_chirho) = match words_chirho.as_slice() {
            [original_chirho] => (*original_chirho, *original_chirho),
            [original_chirho, "as", name_chirho] => (*original_chirho, *name_chirho),
            _ => {
                return Err(error_chirho(
                    field_chirho.line_chirho,
                    format!("the reexport {item_chirho} is written in a way that is not supported"),
                ));
            }
        };
        into_chirho.push(ReexportChirho {
            original_chirho: module_name_chirho(original_chirho, field_chirho)?,
            name_chirho: module_name_chirho(name_chirho, field_chirho)?,
        });
    }
    Ok(())
}

/// Adds one field of a library, or of a branch inside it, to what is built.
fn apply_chirho(
    field_chirho: &FieldChirho<'_>,
    library_chirho: &mut LibraryChirho,
) -> Result<(), CabalErrorChirho> {
    match field_chirho.name_chirho.as_str() {
        "exposed-modules" => {
            modules_chirho(field_chirho, &mut library_chirho.exposed_modules_chirho)
        }
        "other-modules" => modules_chirho(field_chirho, &mut library_chirho.other_modules_chirho),
        "autogen-modules" => {
            modules_chirho(field_chirho, &mut library_chirho.autogen_modules_chirho)
        }
        "reexported-modules" => {
            reexports_chirho(field_chirho, &mut library_chirho.reexported_modules_chirho)
        }
        "default-language" => {
            let language_chirho = single_chirho(field_chirho)?.to_owned();
            match library_chirho
                .default_language_chirho
                .replace(language_chirho)
            {
                None => Ok(()),
                Some(_) => Err(error_chirho(
                    field_chirho.line_chirho,
                    "default-language is given twice",
                )),
            }
        }
        "default-extensions" => {
            items_chirho(field_chirho, &mut library_chirho.default_extensions_chirho)
        }
        "other-extensions" => {
            items_chirho(field_chirho, &mut library_chirho.other_extensions_chirho)
        }
        "build-depends" => {
            dependencies_chirho(field_chirho, &mut library_chirho.build_depends_chirho)
        }
        "cpp-options" => words_chirho(field_chirho, &mut library_chirho.cpp_options_chirho),
        "ghc-options" => words_chirho(field_chirho, &mut library_chirho.ghc_options_chirho),
        "include-dirs" => items_chirho(field_chirho, &mut library_chirho.include_dirs_chirho),
        "hs-source-dirs" => items_chirho(field_chirho, &mut library_chirho.hs_source_dirs_chirho),
        "c-sources" => items_chirho(field_chirho, &mut library_chirho.c_sources_chirho),
        "cmm-sources" => items_chirho(field_chirho, &mut library_chirho.cmm_sources_chirho),
        "js-sources" => items_chirho(field_chirho, &mut library_chirho.js_sources_chirho),
        "buildable" => {
            library_chirho.buildable_chirho &= boolean_chirho(field_chirho)?;
            Ok(())
        }
        name_chirho if LIBRARY_FIELDS_NOT_USED_CHIRHO.contains(&name_chirho) => Ok(()),
        name_chirho => Err(error_chirho(
            field_chirho.line_chirho,
            format!("the library field {name_chirho} is not known"),
        )),
    }
}

/// Adds a section body to the library: its own fields first, then the branches its
/// conditions choose. A branch that is not chosen is read all the same, into nothing, so
/// that a fault in it is found on every target.
// workflow: next-pipeline-chirho/sources-chirho/boot-libraries-chirho (evaluating a library)
fn collect_chirho(
    body_chirho: &[NodeChirho<'_>],
    tests_chirho: &TestsChirho<'_>,
    library_chirho: &mut LibraryChirho,
) -> Result<(), CabalErrorChirho> {
    for node_chirho in body_chirho {
        if let NodeChirho::FieldChirho(field_chirho) = node_chirho {
            apply_chirho(field_chirho, library_chirho)?;
        }
    }
    // Whether a branch of the `if` chain that the last node belongs to was chosen. `None`
    // when the last node was not part of an open chain.
    let mut chain_chirho: Option<bool> = None;
    for node_chirho in body_chirho {
        let NodeChirho::SectionChirho(section_chirho) = node_chirho else {
            chain_chirho = None;
            continue;
        };
        let chosen_chirho = match (section_chirho.keyword_chirho.as_str(), chain_chirho) {
            ("if", _) => {
                let holds_chirho = holds_chirho(
                    section_chirho.argument_chirho,
                    section_chirho.line_chirho,
                    tests_chirho,
                )?;
                chain_chirho = Some(holds_chirho);
                holds_chirho
            }
            ("elif", Some(before_chirho)) => {
                let holds_chirho = holds_chirho(
                    section_chirho.argument_chirho,
                    section_chirho.line_chirho,
                    tests_chirho,
                )?;
                chain_chirho = Some(before_chirho || holds_chirho);
                !before_chirho && holds_chirho
            }
            ("else", Some(before_chirho)) => {
                if !section_chirho.argument_chirho.is_empty() {
                    return Err(error_chirho(
                        section_chirho.line_chirho,
                        "else takes no condition",
                    ));
                }
                chain_chirho = None;
                !before_chirho
            }
            ("elif" | "else", None) => {
                return Err(error_chirho(
                    section_chirho.line_chirho,
                    format!("{} does not follow an if", section_chirho.keyword_chirho),
                ));
            }
            (keyword_chirho, _) => {
                return Err(error_chirho(
                    section_chirho.line_chirho,
                    format!("a {keyword_chirho} section inside a library is not supported"),
                ));
            }
        };
        if chosen_chirho {
            collect_chirho(&section_chirho.body_chirho, tests_chirho, library_chirho)?;
        } else {
            collect_chirho(
                &section_chirho.body_chirho,
                tests_chirho,
                &mut LibraryChirho::default(),
            )?;
        }
    }
    Ok(())
}

/// A `Flag` section: the flag's name in lower case and its default.
fn flag_chirho(section_chirho: &SectionChirho<'_>) -> Result<(String, bool), CabalErrorChirho> {
    let name_chirho = section_chirho.argument_chirho.to_ascii_lowercase();
    if name_chirho.is_empty() || name_chirho.contains(' ') {
        return Err(error_chirho(
            section_chirho.line_chirho,
            "a flag needs one name",
        ));
    }
    // Cabal's default for a flag that names none.
    let mut default_chirho = true;
    for node_chirho in &section_chirho.body_chirho {
        let NodeChirho::FieldChirho(field_chirho) = node_chirho else {
            return Err(error_chirho(
                section_chirho.line_chirho,
                "a section inside a flag is not supported",
            ));
        };
        match field_chirho.name_chirho.as_str() {
            "default" => default_chirho = boolean_chirho(field_chirho)?,
            "manual" => {
                boolean_chirho(field_chirho)?;
            }
            "description" => {}
            name_chirho => {
                return Err(error_chirho(
                    field_chirho.line_chirho,
                    format!("the flag field {name_chirho} is not known"),
                ));
            }
        }
    }
    Ok((name_chirho, default_chirho))
}

/// Puts a value where there must be none yet.
fn set_once_chirho<T>(
    slot_chirho: &mut Option<T>,
    value_chirho: T,
    field_chirho: &FieldChirho<'_>,
) -> Result<(), CabalErrorChirho> {
    match slot_chirho.replace(value_chirho) {
        None => Ok(()),
        Some(_) => Err(error_chirho(
            field_chirho.line_chirho,
            format!("{} is given twice", field_chirho.name_chirho),
        )),
    }
}

/// The library of the cabal file `text_chirho` as `environment_chirho` builds it.
// workflow: next-pipeline-chirho/sources-chirho/boot-libraries-chirho (evaluating a library)
pub fn evaluate_chirho(
    text_chirho: &str,
    environment_chirho: &CabalEnvironmentChirho<'_>,
) -> Result<LibraryChirho, CabalErrorChirho> {
    let mut text_chirho = text_chirho.to_owned();
    for (name_chirho, value_chirho) in environment_chirho.substitutions_chirho {
        text_chirho = text_chirho.replace(&format!("@{name_chirho}@"), value_chirho);
    }
    let nodes_chirho = layout_chirho::parse_chirho(&text_chirho)?;

    let mut name_chirho = None;
    let mut version_numbers_chirho = None;
    let mut spec_chirho = None;
    let mut flags_chirho: Vec<(String, bool)> = Vec::new();
    let mut library_section_chirho = None;
    for node_chirho in &nodes_chirho {
        match node_chirho {
            NodeChirho::FieldChirho(field_chirho) => match field_chirho.name_chirho.as_str() {
                "name" => set_once_chirho(
                    &mut name_chirho,
                    single_chirho(field_chirho)?.to_owned(),
                    field_chirho,
                )?,
                "version" => {
                    let numbers_chirho =
                        version_chirho(single_chirho(field_chirho)?, field_chirho.line_chirho)?;
                    set_once_chirho(&mut version_numbers_chirho, numbers_chirho, field_chirho)?;
                }
                "cabal-version" => {
                    let written_chirho = single_chirho(field_chirho)?;
                    if !SPEC_VERSIONS_CHIRHO.contains(&written_chirho) {
                        return Err(error_chirho(
                            field_chirho.line_chirho,
                            format!(
                                "cabal-version {written_chirho} is not one this reader follows"
                            ),
                        ));
                    }
                    set_once_chirho(&mut spec_chirho, (), field_chirho)?;
                }
                other_chirho if PACKAGE_FIELDS_NOT_USED_CHIRHO.contains(&other_chirho) => {}
                other_chirho => {
                    return Err(error_chirho(
                        field_chirho.line_chirho,
                        format!("the package field {other_chirho} is not known"),
                    ));
                }
            },
            NodeChirho::SectionChirho(section_chirho) => match section_chirho
                .keyword_chirho
                .as_str()
            {
                "flag" => {
                    let flag_chirho = flag_chirho(section_chirho)?;
                    if flags_chirho
                        .iter()
                        .any(|(declared_chirho, _)| *declared_chirho == flag_chirho.0)
                    {
                        return Err(error_chirho(
                            section_chirho.line_chirho,
                            format!("the flag {} is declared twice", flag_chirho.0),
                        ));
                    }
                    flags_chirho.push(flag_chirho);
                }
                "source-repository" => {}
                "library" => {
                    if !section_chirho.argument_chirho.is_empty() {
                        return Err(error_chirho(
                            section_chirho.line_chirho,
                            "a named library is not supported",
                        ));
                    }
                    if library_section_chirho.replace(section_chirho).is_some() {
                        return Err(error_chirho(section_chirho.line_chirho, "a second library"));
                    }
                }
                other_chirho => {
                    return Err(error_chirho(
                        section_chirho.line_chirho,
                        format!("a {other_chirho} section is not supported"),
                    ));
                }
            },
        }
    }

    for (name_chirho, value_chirho) in environment_chirho.flags_chirho {
        let name_chirho = name_chirho.to_ascii_lowercase();
        let declared_chirho = flags_chirho
            .iter_mut()
            .find(|(declared_chirho, _)| *declared_chirho == name_chirho)
            .ok_or_else(|| {
                error_chirho(
                    0,
                    format!("the flag {name_chirho} is set and the file does not declare it"),
                )
            })?;
        declared_chirho.1 = *value_chirho;
    }
    let tests_chirho = TestsChirho::new_chirho(
        environment_chirho.os_chirho,
        environment_chirho.arch_chirho,
        &flags_chirho,
    )?;

    let missing_chirho =
        |what_chirho: &str| error_chirho(0, format!("the file has no {what_chirho}"));
    spec_chirho.ok_or_else(|| missing_chirho("cabal-version"))?;
    let section_chirho = library_section_chirho.ok_or_else(|| missing_chirho("library"))?;
    let mut library_chirho = LibraryChirho {
        name_chirho: name_chirho.ok_or_else(|| missing_chirho("name"))?,
        version_chirho: version_numbers_chirho.ok_or_else(|| missing_chirho("version"))?,
        buildable_chirho: true,
        ..LibraryChirho::default()
    };
    collect_chirho(
        &section_chirho.body_chirho,
        &tests_chirho,
        &mut library_chirho,
    )?;
    if library_chirho.hs_source_dirs_chirho.is_empty() {
        library_chirho.hs_source_dirs_chirho.push(".".to_owned());
    }
    Ok(library_chirho)
}
