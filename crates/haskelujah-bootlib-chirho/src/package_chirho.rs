// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! The three embedded packages and how each is built for a target: its modules and where
//! their sources are, the packages it sees, and its preprocessor run.
//! workflow: next-pipeline-chirho/sources-chirho/boot-libraries-chirho

use std::fmt;

use haskelujah_cpp_chirho::{
    CppErrorChirho, FileReaderChirho, GhcCppChirho, GhcPlatformChirho, LimitsChirho,
    PackageVersionChirho, ghc_preprocess_chirho,
};

use crate::cabal_chirho::{
    CabalEnvironmentChirho, CabalErrorChirho, LibraryChirho, evaluate_chirho,
};
use crate::files_chirho::{EmbeddedReaderChirho, embedded_file_chirho};
use crate::profile_chirho::{
    BootProfileChirho, GHC_INTERNAL_FLAGS_CHIRHO, PACKAGE_MACROS_NAME_CHIRHO,
    PROJECT_VERSION_FOR_LIB_CHIRHO, RTS_INCLUDE_CHIRHO,
};

/// The name of GHC's runtime as a package. Its sources are not embedded: this compiler
/// has a runtime of its own, and only the package's version and headers are GHC's.
const RTS_PACKAGE_CHIRHO: &str = "rts";

/// A package whose sources this crate carries.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BootPackageChirho {
    GhcInternalChirho,
    GhcPrimChirho,
    BaseChirho,
}

impl BootPackageChirho {
    /// Every embedded package, each after the ones it depends on.
    pub const ALL_CHIRHO: [Self; 3] = [
        Self::GhcInternalChirho,
        Self::GhcPrimChirho,
        Self::BaseChirho,
    ];

    pub fn name_chirho(self) -> &'static str {
        match self {
            Self::GhcInternalChirho => "ghc-internal",
            Self::GhcPrimChirho => "ghc-prim",
            Self::BaseChirho => "base",
        }
    }

    pub fn named_chirho(name_chirho: &str) -> Option<Self> {
        Self::ALL_CHIRHO
            .into_iter()
            .find(|package_chirho| package_chirho.name_chirho() == name_chirho)
    }

    /// The package's directory under `vendor-chirho/`, as in GHC's source tree.
    pub fn root_chirho(self) -> &'static str {
        match self {
            Self::GhcInternalChirho => "ghc-9.14.1/libraries/ghc-internal",
            Self::GhcPrimChirho => "ghc-9.14.1/libraries/ghc-prim",
            Self::BaseChirho => "ghc-9.14.1/libraries/base",
        }
    }

    /// The package's cabal file in its directory. GHC's `configure` fills in the two that
    /// end in `.in`.
    pub fn cabal_file_chirho(self) -> &'static str {
        match self {
            Self::GhcInternalChirho => "ghc-internal.cabal.in",
            Self::GhcPrimChirho => "ghc-prim.cabal",
            Self::BaseChirho => "base.cabal.in",
        }
    }

    /// The headers GHC's build generates for this package on a target, as a directory for
    /// the preprocessor.
    fn generated_include_chirho(self, target_chirho: &BootProfileChirho) -> Option<String> {
        (self == Self::GhcInternalChirho).then(|| {
            format!(
                "/{}/ghc-internal/include",
                target_chirho.generated_root_chirho
            )
        })
    }

    /// The package's library as its cabal file describes it for a target.
    // workflow: next-pipeline-chirho/sources-chirho/boot-libraries-chirho (evaluating a library)
    pub fn library_chirho(
        self,
        target_chirho: &BootProfileChirho,
    ) -> Result<LibraryChirho, BootErrorChirho> {
        let file_chirho = format!("{}/{}", self.root_chirho(), self.cabal_file_chirho());
        let text_chirho = embedded_file_chirho(&file_chirho)
            .ok_or_else(|| BootErrorChirho::PlanChirho(format!("{file_chirho} is not embedded")))?;
        let flags_chirho: &[(&str, bool)] = match self {
            Self::GhcInternalChirho => GHC_INTERNAL_FLAGS_CHIRHO,
            Self::GhcPrimChirho | Self::BaseChirho => &[],
        };
        let library_chirho = evaluate_chirho(
            text_chirho,
            &CabalEnvironmentChirho {
                os_chirho: target_chirho.cabal_os_chirho,
                arch_chirho: target_chirho.cabal_arch_chirho,
                flags_chirho,
                substitutions_chirho: &[("ProjectVersionForLib", PROJECT_VERSION_FOR_LIB_CHIRHO)],
            },
        )
        .map_err(|error_chirho| BootErrorChirho::CabalChirho {
            file_chirho: file_chirho.clone(),
            error_chirho,
        })?;
        if library_chirho.name_chirho != self.name_chirho() {
            return Err(BootErrorChirho::PlanChirho(format!(
                "{file_chirho} describes {}, not {}",
                library_chirho.name_chirho,
                self.name_chirho()
            )));
        }
        if !library_chirho.buildable_chirho {
            return Err(BootErrorChirho::PlanChirho(format!(
                "{} cannot be built with this compiler's flags",
                self.name_chirho()
            )));
        }
        Ok(library_chirho)
    }
}

/// Why the embedded packages could not be planned. Both kinds mean this crate and the
/// sources it carries do not fit together; neither is a fault of a user's program.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BootErrorChirho {
    /// A cabal file holds something the reader in this crate does not know.
    CabalChirho {
        /// The file's path under `vendor-chirho/`.
        file_chirho: String,
        error_chirho: CabalErrorChirho,
    },
    /// The packages do not fit together as their cabal files ask.
    PlanChirho(String),
}

impl fmt::Display for BootErrorChirho {
    fn fmt(&self, formatter_chirho: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CabalChirho {
                file_chirho,
                error_chirho,
            } => write!(formatter_chirho, "{file_chirho}: {error_chirho}"),
            Self::PlanChirho(message_chirho) => formatter_chirho.write_str(message_chirho),
        }
    }
}

impl std::error::Error for BootErrorChirho {}

/// What kind of file a module's source is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SourceKindChirho {
    /// A `.hs` file.
    HaskellChirho,
    /// A `.hsc` file, which `hsc2hs` turns into Haskell first.
    HscChirho,
    /// A `.hs-boot` file: the module's interface for the modules it imports in a cycle.
    BootChirho,
}

impl SourceKindChirho {
    /// How the name of a file of this kind ends.
    pub const fn ending_chirho(self) -> &'static str {
        match self {
            Self::HaskellChirho => ".hs",
            Self::HscChirho => ".hsc",
            Self::BootChirho => ".hs-boot",
        }
    }

    /// The kind of the file a path names. The end of the name says it, which is how GHC
    /// and Cabal tell sources apart. `None` for every other name.
    pub fn of_path_chirho(path_chirho: &str) -> Option<Self> {
        [Self::HaskellChirho, Self::HscChirho, Self::BootChirho]
            .into_iter()
            .find(|kind_chirho| path_chirho.ends_with(kind_chirho.ending_chirho()))
    }
}

/// The embedded source of a module.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModuleSourceChirho {
    /// The file's path in its package, such as `src/GHC/Internal/Base.hs`. It is the name
    /// the file is compiled under.
    pub path_chirho: String,
    pub kind_chirho: SourceKindChirho,
    pub text_chirho: &'static str,
}

/// What one source adds to its package's preprocessor run. GHC takes both from the flags
/// the source is compiled with, the ones in its own `OPTIONS_GHC` among them, so neither
/// has a default here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SourceOptionsChirho<'a> {
    /// Preprocessor words after the package's own: `-D`, `-U`, `-I` and `-include`.
    pub cpp_options_chirho: &'a [&'a str],
    /// `-fignore-asserts`, which `-O` turns on. It defines
    /// `__GLASGOW_HASKELL_ASSERTS_IGNORED__`.
    pub ignore_asserts_chirho: bool,
}

/// One embedded package as it is built for a target.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BootLibraryChirho {
    pub package_chirho: BootPackageChirho,
    pub target_chirho: BootProfileChirho,
    /// The platform the compiler itself runs on, which sources can ask for as
    /// `_BUILD_OS` and `_BUILD_ARCH`.
    pub build_chirho: GhcPlatformChirho,
    pub library_chirho: LibraryChirho,
    /// The packages this one names in `build-depends`, with the versions they have here,
    /// in the order of the cabal file. They are the packages its modules can import from,
    /// and the ones GHC defines `VERSION_` and `MIN_VERSION_` macros for.
    pub exposed_packages_chirho: Vec<(String, Vec<u32>)>,
    /// The `-I` directories of a preprocessor run: the package's own, then those of every
    /// package it depends on, directly or not. A relative one is in the package's directory.
    pub include_directories_chirho: Vec<String>,
    /// The bounds of each preprocessor run.
    pub limits_chirho: LimitsChirho,
}

impl BootLibraryChirho {
    /// Works out how `package_chirho` is built for `target_chirho` by a compiler that
    /// runs on `build_chirho`.
    // workflow: next-pipeline-chirho/sources-chirho/boot-libraries-chirho (planning a package)
    pub fn plan_chirho(
        package_chirho: BootPackageChirho,
        target_chirho: &BootProfileChirho,
        build_chirho: GhcPlatformChirho,
    ) -> Result<Self, BootErrorChirho> {
        let library_chirho = package_chirho.library_chirho(target_chirho)?;
        let mut include_directories_chirho = library_chirho.include_dirs_chirho.clone();
        include_directories_chirho.extend(package_chirho.generated_include_chirho(target_chirho));
        let mut exposed_packages_chirho = Vec::new();
        let mut seen_chirho = vec![package_chirho.name_chirho().to_owned()];
        for dependency_chirho in &library_chirho.build_depends_chirho {
            let version_chirho = add_dependency_chirho(
                &dependency_chirho.name_chirho,
                target_chirho,
                &mut seen_chirho,
                &mut include_directories_chirho,
            )?;
            if !dependency_chirho
                .range_chirho
                .admits_chirho(&version_chirho)
            {
                return Err(BootErrorChirho::PlanChirho(format!(
                    "{} asks for a {} that version {version_chirho:?} is not",
                    package_chirho.name_chirho(),
                    dependency_chirho.name_chirho
                )));
            }
            exposed_packages_chirho.push((dependency_chirho.name_chirho.clone(), version_chirho));
        }
        Ok(Self {
            package_chirho,
            target_chirho: *target_chirho,
            build_chirho,
            library_chirho,
            exposed_packages_chirho,
            include_directories_chirho,
            limits_chirho: LimitsChirho::DEFAULT_CHIRHO,
        })
    }

    /// The modules the package compiles, exposed ones first.
    pub fn modules_chirho(&self) -> impl Iterator<Item = &str> {
        self.library_chirho
            .exposed_modules_chirho
            .iter()
            .chain(&self.library_chirho.other_modules_chirho)
            .map(String::as_str)
    }

    /// The first embedded file that one of the source directories has for the module as
    /// one of the kinds, searched as Cabal searches: directory by directory.
    fn find_chirho(
        &self,
        module_chirho: &str,
        kinds_chirho: &[SourceKindChirho],
    ) -> Option<ModuleSourceChirho> {
        let file_chirho = module_chirho.replace('.', "/");
        self.library_chirho
            .hs_source_dirs_chirho
            .iter()
            .flat_map(|directory_chirho| {
                kinds_chirho
                    .iter()
                    .map(move |kind_chirho| (directory_chirho, kind_chirho))
            })
            .find_map(|(directory_chirho, kind_chirho)| {
                let ending_chirho = kind_chirho.ending_chirho();
                let path_chirho = if directory_chirho == "." {
                    format!("{file_chirho}{ending_chirho}")
                } else {
                    format!("{directory_chirho}/{file_chirho}{ending_chirho}")
                };
                let text_chirho = embedded_file_chirho(&format!(
                    "{}/{path_chirho}",
                    self.package_chirho.root_chirho()
                ))?;
                Some(ModuleSourceChirho {
                    path_chirho,
                    kind_chirho: *kind_chirho,
                    text_chirho,
                })
            })
    }

    /// The source of a module of this package: its `.hs` file, or else its `.hsc` file.
    /// There is none for a module the build writes itself.
    ///
    /// A `.hsc` file is given so that its module is counted. It is not Haskell yet, and
    /// [`Self::ready_chirho`] refuses it until `hsc2hs` is part of this compiler.
    pub fn module_source_chirho(&self, module_chirho: &str) -> Option<ModuleSourceChirho> {
        self.find_chirho(
            module_chirho,
            &[SourceKindChirho::HaskellChirho, SourceKindChirho::HscChirho],
        )
    }

    /// The `.hs-boot` file of a module, when it has one.
    pub fn boot_source_chirho(&self, module_chirho: &str) -> Option<ModuleSourceChirho> {
        self.find_chirho(module_chirho, &[SourceKindChirho::BootChirho])
    }

    /// Reads the embedded files as a preprocessor run of this package names them.
    pub fn reader_chirho(&self) -> EmbeddedReaderChirho {
        EmbeddedReaderChirho {
            root_chirho: self.package_chirho.root_chirho(),
        }
    }

    /// Preprocesses a source of this package as GHC 9.14.1 does when the source turns the
    /// CPP extension on, with every header read from the embedded files. `main_name_chirho`
    /// is the source's path in the package, as in [`ModuleSourceChirho::path_chirho`].
    ///
    /// This is the preprocessor run and nothing before it: it does not ask what kind of
    /// file the text is from, or what its header says. [`Self::ready_chirho`] does both,
    /// and is the entry for a module's source.
    pub fn preprocess_chirho(
        &self,
        main_name_chirho: &str,
        main_text_chirho: &str,
        source_chirho: &SourceOptionsChirho<'_>,
    ) -> Result<String, CppErrorChirho> {
        self.preprocess_with_chirho(
            main_name_chirho,
            main_text_chirho,
            source_chirho,
            &self.reader_chirho(),
        )
    }

    /// [`Self::preprocess_chirho`] with the files read through `reader_chirho`, which can
    /// put other files in front of the embedded ones.
    // workflow: next-pipeline-chirho/sources-chirho/boot-libraries-chirho (preprocessing a source)
    pub fn preprocess_with_chirho(
        &self,
        main_name_chirho: &str,
        main_text_chirho: &str,
        source_chirho: &SourceOptionsChirho<'_>,
        reader_chirho: &dyn FileReaderChirho,
    ) -> Result<String, CppErrorChirho> {
        let options_chirho: Vec<&str> = self
            .library_chirho
            .cpp_options_chirho
            .iter()
            .map(String::as_str)
            .chain(source_chirho.cpp_options_chirho.iter().copied())
            .collect();
        let include_directories_chirho: Vec<&str> = self
            .include_directories_chirho
            .iter()
            .map(String::as_str)
            .collect();
        let packages_chirho: Vec<PackageVersionChirho<'_>> = self
            .exposed_packages_chirho
            .iter()
            .map(|(name_chirho, version_chirho)| PackageVersionChirho {
                name_chirho,
                version_chirho,
            })
            .collect();
        // GHC takes `ghcversion.h` from the include directories of its `rts` package.
        let version_header_chirho = format!(
            "/{}/rts/include/ghcversion.h",
            self.target_chirho.generated_root_chirho
        );
        ghc_preprocess_chirho(
            main_name_chirho,
            main_text_chirho,
            &GhcCppChirho {
                target_chirho: self.target_chirho.platform_chirho,
                build_chirho: self.build_chirho,
                user_options_chirho: &options_chirho,
                include_directories_chirho: &include_directories_chirho,
                ghc_version_header_chirho: &version_header_chirho,
                packages_chirho: &packages_chirho,
                package_macros_name_chirho: PACKAGE_MACROS_NAME_CHIRHO,
                ignore_asserts_chirho: source_chirho.ignore_asserts_chirho,
                reader_chirho,
                limits_chirho: self.limits_chirho,
            },
        )
    }
}

/// The version of a package another one depends on. The first time a package is met, its
/// include directories and those of its own dependencies are added, which is the order
/// GHC lists them in: a package before what it depends on.
fn add_dependency_chirho(
    name_chirho: &str,
    target_chirho: &BootProfileChirho,
    seen_chirho: &mut Vec<String>,
    include_directories_chirho: &mut Vec<String>,
) -> Result<Vec<u32>, BootErrorChirho> {
    let first_chirho = !seen_chirho
        .iter()
        .any(|seen_chirho| seen_chirho == name_chirho);
    if first_chirho {
        seen_chirho.push(name_chirho.to_owned());
    }
    if name_chirho == RTS_PACKAGE_CHIRHO {
        if first_chirho {
            include_directories_chirho.push(RTS_INCLUDE_CHIRHO.to_owned());
            include_directories_chirho.push(format!(
                "/{}/rts/include",
                target_chirho.generated_root_chirho
            ));
        }
        return Ok(target_chirho.rts_version_chirho.to_vec());
    }
    let package_chirho = BootPackageChirho::named_chirho(name_chirho).ok_or_else(|| {
        BootErrorChirho::PlanChirho(format!("the package {name_chirho} is not embedded"))
    })?;
    let library_chirho = package_chirho.library_chirho(target_chirho)?;
    if first_chirho {
        include_directories_chirho.extend(library_chirho.include_dirs_chirho.iter().map(
            |directory_chirho| format!("/{}/{directory_chirho}", package_chirho.root_chirho()),
        ));
        include_directories_chirho.extend(package_chirho.generated_include_chirho(target_chirho));
        for dependency_chirho in &library_chirho.build_depends_chirho {
            add_dependency_chirho(
                &dependency_chirho.name_chirho,
                target_chirho,
                seen_chirho,
                include_directories_chirho,
            )?;
        }
    }
    Ok(library_chirho.version_chirho)
}
