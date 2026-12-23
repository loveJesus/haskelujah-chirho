// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! The interface file as a whole: its shared tables, and a module or a declaration read
//! out of it when somebody asks.
//! workflow: next-pipeline-chirho/sources-chirho/library-interfaces-chirho

use std::collections::HashMap;
use std::ops::Range;
use std::sync::OnceLock;

use super::codec_chirho::{
    CodecChirho, InterfaceErrorChirho, ReaderChirho, interface_enum_chirho, interface_struct_chirho,
};
use super::syntax_chirho::{
    AvailInfoChirho, FixityChirho, IfaceClsInstChirho, IfaceCompleteMatchChirho, IfaceDeclChirho,
    IfaceDefaultChirho, IfaceFamInstChirho, IfaceWarningsChirho, SafeHaskellModeChirho,
};

pub(super) const MAGIC_CHIRHO: &[u8] = b"HKIFACE1";

static COMPRESSED_CHIRHO: &[u8] =
    include_bytes!("../../interfaces-chirho/ghc-9.14.1-aarch64-apple-darwin-chirho.iface.zz");

/// More than the file takes unpacked; a damaged one cannot ask for all of memory.
const UNPACKED_LIMIT_CHIRHO: usize = 64 << 20;

/// An index into one of the file's tables.
macro_rules! table_id_chirho {
    ($(#[$meta_chirho:meta])* $name_chirho:ident) => {
        $(#[$meta_chirho])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub struct $name_chirho(pub u32);

        impl $name_chirho {
            pub fn index_chirho(self) -> usize {
                self.0 as usize
            }
        }

        impl CodecChirho for $name_chirho {
            fn read_chirho(
                reader_chirho: &mut ReaderChirho<'_>,
            ) -> Result<Self, InterfaceErrorChirho> {
                reader_chirho.number_chirho().map(Self)
            }
            #[cfg(test)]
            fn write_chirho(&self, out_chirho: &mut Vec<u8>) {
                self.0.write_chirho(out_chirho);
            }
        }
    };
}

table_id_chirho! {
    /// GHC's `FastString`: equal texts have the same index.
    StringIdChirho
}
table_id_chirho! {
    /// GHC's external `Name`: the same thing has the same index in every module.
    NameIdChirho
}
table_id_chirho! { ModuleIdChirho }
table_id_chirho! { PackageIdChirho }

interface_enum_chirho! {
    #[derive(Copy)]
    pub enum InterfaceNameSpaceChirho {
        0 => VarNameChirho,
        /// A record field, with the type's first constructor or the pattern synonym.
        1 => FldNameChirho(parent_chirho: StringIdChirho),
        2 => DataNameChirho,
        3 => TvNameChirho,
        4 => TcClsNameChirho,
    }
}

interface_struct_chirho! {
    #[derive(Copy)]
    pub struct InterfaceOccNameChirho {
        pub space_chirho: InterfaceNameSpaceChirho,
        pub text_chirho: StringIdChirho,
    }
}

interface_struct_chirho! {
    #[derive(Copy)]
    pub struct InterfaceNameChirho {
        pub module_chirho: ModuleIdChirho,
        pub occ_chirho: InterfaceOccNameChirho,
    }
}

interface_struct_chirho! {
    #[derive(Copy)]
    pub struct InterfaceModuleChirho {
        pub package_chirho: PackageIdChirho,
        pub name_chirho: StringIdChirho,
    }
}

interface_struct_chirho! {
    pub struct InterfacePackageChirho {
        pub name_chirho: StringIdChirho,
        pub version_chirho: StringIdChirho,
        /// Modules it exposes that are another package's, under the names it gives them.
        pub reexports_chirho: Vec<(StringIdChirho, ModuleIdChirho)>,
    }
}

/// Where a declaration stands in the file and what it puts in scope.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct DeclIndexChirho {
    /// Its own name, then a data type's constructors, or a class's associated families and
    /// methods. Record selectors have declarations of their own. A newtype's coercion
    /// `N:T` is not here: it follows from the newtype.
    pub binders_chirho: Vec<NameIdChirho>,
    length_chirho: u32,
    start_chirho: usize,
}

impl CodecChirho for DeclIndexChirho {
    fn read_chirho(reader_chirho: &mut ReaderChirho<'_>) -> Result<Self, InterfaceErrorChirho> {
        Ok(Self {
            binders_chirho: Vec::read_chirho(reader_chirho)?,
            length_chirho: reader_chirho.number_chirho()?,
            // Known once the module's head is read: the declarations follow it.
            start_chirho: 0,
        })
    }
    #[cfg(test)]
    fn write_chirho(&self, out_chirho: &mut Vec<u8>) {
        self.binders_chirho.write_chirho(out_chirho);
        self.length_chirho.write_chirho(out_chirho);
    }
}

interface_struct_chirho! {
    /// `ModIface`: what importing a module can need, but for the declarations themselves,
    /// which [`LibraryInterfacesChirho::decl_chirho`] reads one at a time.
    pub struct ModIfaceChirho {
        pub mi_module_chirho: ModuleIdChirho,
        /// Its package exposes it.
        pub exposed_chirho: bool,
        pub mi_trust_chirho: SafeHaskellModeChirho,
        /// Trusting it takes trusting its package.
        pub mi_trust_pkg_chirho: bool,
        /// It has orphan instances or rules.
        pub mi_orphan_chirho: bool,
        /// It has family instances.
        pub mi_finsts_chirho: bool,
        /// The modules below it with orphans.
        pub dep_orphs_chirho: Vec<ModuleIdChirho>,
        /// The modules below it with family instances.
        pub dep_finsts_chirho: Vec<ModuleIdChirho>,
        pub mi_exports_chirho: Vec<AvailInfoChirho>,
        pub mi_fixities_chirho: Vec<(InterfaceOccNameChirho, FixityChirho)>,
        pub mi_warns_chirho: IfaceWarningsChirho,
        pub mi_defaults_chirho: Vec<IfaceDefaultChirho>,
        pub mi_insts_chirho: Vec<IfaceClsInstChirho>,
        pub mi_fam_insts_chirho: Vec<IfaceFamInstChirho>,
        pub mi_complete_matches_chirho: Vec<IfaceCompleteMatchChirho>,
        /// The declarations of GHC's own interface.
        pub mi_decls_chirho: Vec<DeclIndexChirho>,
        /// Declarations GHC leaves out of its interface because it has them built in.
        pub wired_in_chirho: Vec<DeclIndexChirho>,
    }
}

/// The typed interfaces of the libraries that come with GHC.
pub struct LibraryInterfacesChirho {
    pub(super) bytes_chirho: Vec<u8>,
    text_chirho: String,
    strings_chirho: Vec<Range<usize>>,
    version_chirho: StringIdChirho,
    platform_chirho: StringIdChirho,
    packages_chirho: Vec<InterfacePackageChirho>,
    modules_chirho: Vec<InterfaceModuleChirho>,
    names_chirho: Vec<InterfaceNameChirho>,
    /// The modules with an interface here, in the file's order, and where it stands.
    directory_chirho: Vec<(ModuleIdChirho, Range<usize>)>,
    places_chirho: HashMap<ModuleIdChirho, usize>,
}

impl LibraryInterfacesChirho {
    /// The interfaces inside the compiler, unpacked the first time they are asked for.
    ///
    /// # Panics
    ///
    /// If the compiler was built with a damaged file, which its own tests refuse.
    pub fn embedded_chirho() -> &'static Self {
        static LIBRARY_CHIRHO: OnceLock<LibraryInterfacesChirho> = OnceLock::new();
        LIBRARY_CHIRHO.get_or_init(|| {
            let bytes_chirho = miniz_oxide::inflate::decompress_to_vec_zlib_with_limit(
                COMPRESSED_CHIRHO,
                UNPACKED_LIMIT_CHIRHO,
            )
            .expect("the embedded library interfaces unpack");
            Self::new_chirho(bytes_chirho).expect("the embedded library interfaces are whole")
        })
    }

    fn new_chirho(bytes_chirho: Vec<u8>) -> Result<Self, InterfaceErrorChirho> {
        let reader_chirho = &mut ReaderChirho::new_chirho(&bytes_chirho);
        if reader_chirho.take_chirho(MAGIC_CHIRHO.len(), "header")? != MAGIC_CHIRHO {
            return Err(reader_chirho.error_chirho("header"));
        }
        let lengths_chirho = Vec::<u32>::read_chirho(reader_chirho)?;
        let mut strings_chirho = Vec::with_capacity(lengths_chirho.len());
        let mut end_chirho = 0_usize;
        for length_chirho in lengths_chirho {
            let start_chirho = end_chirho;
            end_chirho += length_chirho as usize;
            strings_chirho.push(start_chirho..end_chirho);
        }
        let text_chirho = std::str::from_utf8(reader_chirho.take_chirho(end_chirho, "text")?)
            .map_err(|_| reader_chirho.error_chirho("UTF-8 text"))?
            .to_owned();
        if strings_chirho
            .iter()
            .any(|range_chirho| !text_chirho.is_char_boundary(range_chirho.start))
        {
            return Err(reader_chirho.error_chirho("string of whole characters"));
        }
        let version_chirho = StringIdChirho::read_chirho(reader_chirho)?;
        let platform_chirho = StringIdChirho::read_chirho(reader_chirho)?;
        let packages_chirho = Vec::read_chirho(reader_chirho)?;
        let modules_chirho = Vec::read_chirho(reader_chirho)?;
        let names_chirho = Vec::read_chirho(reader_chirho)?;
        let sizes_chirho = Vec::<(ModuleIdChirho, u32)>::read_chirho(reader_chirho)?;
        let mut directory_chirho = Vec::with_capacity(sizes_chirho.len());
        for (module_chirho, size_chirho) in sizes_chirho {
            let start_chirho = reader_chirho.at_chirho();
            reader_chirho.take_chirho(size_chirho as usize, "module")?;
            directory_chirho.push((module_chirho, start_chirho..reader_chirho.at_chirho()));
        }
        reader_chirho.end_chirho()?;
        let places_chirho = directory_chirho
            .iter()
            .enumerate()
            .map(|(place_chirho, (module_chirho, _))| (*module_chirho, place_chirho))
            .collect();
        Ok(Self {
            bytes_chirho,
            text_chirho,
            strings_chirho,
            version_chirho,
            platform_chirho,
            packages_chirho,
            modules_chirho,
            names_chirho,
            directory_chirho,
            places_chirho,
        })
    }

    /// The version of the GHC that wrote the interfaces.
    pub fn compiler_version_chirho(&self) -> &str {
        self.string_chirho(self.version_chirho)
    }

    /// The target they are for. The system libraries' types differ between targets.
    pub fn platform_chirho(&self) -> &str {
        self.string_chirho(self.platform_chirho)
    }

    pub fn string_chirho(&self, string_chirho: StringIdChirho) -> &str {
        &self.text_chirho[self.strings_chirho[string_chirho.index_chirho()].clone()]
    }

    /// How many texts there are; a [`StringIdChirho`] is less.
    pub fn string_count_chirho(&self) -> usize {
        self.strings_chirho.len()
    }

    /// Every name in the file; a [`NameIdChirho`] is an index into it.
    pub fn names_chirho(&self) -> &[InterfaceNameChirho] {
        &self.names_chirho
    }

    pub fn name_chirho(&self, name_chirho: NameIdChirho) -> InterfaceNameChirho {
        self.names_chirho[name_chirho.index_chirho()]
    }

    /// Every package; a [`PackageIdChirho`] is an index into it.
    pub fn packages_chirho(&self) -> &[InterfacePackageChirho] {
        &self.packages_chirho
    }

    /// Every module the file mentions; a [`ModuleIdChirho`] is an index into it.
    pub fn modules_chirho(&self) -> &[InterfaceModuleChirho] {
        &self.modules_chirho
    }

    pub fn module_chirho(&self, module_chirho: ModuleIdChirho) -> InterfaceModuleChirho {
        self.modules_chirho[module_chirho.index_chirho()]
    }

    /// The modules with an interface here, by package and then by name.
    pub fn interface_modules_chirho(&self) -> impl Iterator<Item = ModuleIdChirho> {
        self.directory_chirho
            .iter()
            .map(|(module_chirho, _)| *module_chirho)
    }

    /// A module's interface, nothing if the file has none for it.
    pub fn interface_chirho(
        &self,
        module_chirho: ModuleIdChirho,
    ) -> Result<Option<ModIfaceChirho>, InterfaceErrorChirho> {
        let Some(place_chirho) = self.places_chirho.get(&module_chirho) else {
            return Ok(None);
        };
        let body_chirho = self.directory_chirho[*place_chirho].1.clone();
        let reader_chirho = &mut ReaderChirho::new_chirho(&self.bytes_chirho[body_chirho.clone()]);
        let mut iface_chirho = ModIfaceChirho::read_chirho(reader_chirho)?;
        for index_chirho in iface_chirho
            .mi_decls_chirho
            .iter_mut()
            .chain(&mut iface_chirho.wired_in_chirho)
        {
            index_chirho.start_chirho = body_chirho.start + reader_chirho.at_chirho();
            reader_chirho.take_chirho(index_chirho.length_chirho as usize, "declaration")?;
        }
        reader_chirho.end_chirho()?;
        Ok(Some(iface_chirho))
    }

    /// The declaration at a place in the file.
    pub fn decl_chirho(
        &self,
        index_chirho: &DeclIndexChirho,
    ) -> Result<IfaceDeclChirho, InterfaceErrorChirho> {
        let end_chirho = index_chirho.start_chirho + index_chirho.length_chirho as usize;
        let reader_chirho = &mut ReaderChirho::new_chirho(
            &self.bytes_chirho[index_chirho.start_chirho..end_chirho],
        );
        let decl_chirho = IfaceDeclChirho::read_chirho(reader_chirho)?;
        reader_chirho.end_chirho()?;
        Ok(decl_chirho)
    }

    /// The whole file again, from what the reader made of it.
    #[cfg(test)]
    pub(super) fn write_chirho(&self) -> Result<Vec<u8>, InterfaceErrorChirho> {
        use super::codec_chirho::write_length_chirho;

        let mut out_chirho = MAGIC_CHIRHO.to_vec();
        write_length_chirho(self.strings_chirho.len(), &mut out_chirho);
        for range_chirho in &self.strings_chirho {
            write_length_chirho(range_chirho.len(), &mut out_chirho);
        }
        for range_chirho in &self.strings_chirho {
            out_chirho.extend(self.text_chirho[range_chirho.clone()].bytes());
        }
        self.version_chirho.write_chirho(&mut out_chirho);
        self.platform_chirho.write_chirho(&mut out_chirho);
        self.packages_chirho.write_chirho(&mut out_chirho);
        self.modules_chirho.write_chirho(&mut out_chirho);
        self.names_chirho.write_chirho(&mut out_chirho);
        let mut bodies_chirho = Vec::new();
        write_length_chirho(self.directory_chirho.len(), &mut out_chirho);
        for module_chirho in self.interface_modules_chirho() {
            let start_chirho = bodies_chirho.len();
            let iface_chirho = self
                .interface_chirho(module_chirho)?
                .expect("a module of the directory");
            iface_chirho.write_chirho(&mut bodies_chirho);
            for index_chirho in iface_chirho
                .mi_decls_chirho
                .iter()
                .chain(&iface_chirho.wired_in_chirho)
            {
                self.decl_chirho(index_chirho)?
                    .write_chirho(&mut bodies_chirho);
            }
            module_chirho.write_chirho(&mut out_chirho);
            write_length_chirho(bodies_chirho.len() - start_chirho, &mut out_chirho);
        }
        out_chirho.append(&mut bodies_chirho);
        Ok(out_chirho)
    }
}
