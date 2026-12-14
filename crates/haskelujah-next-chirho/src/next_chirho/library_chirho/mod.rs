// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Driver-owned, embedded actual-source slices. No developer reference path is consulted.
//! workflow: next-pipeline-chirho/ghc-implementation-map-chirho
use super::{NextErrorChirho, NextErrorKindChirho};
use haskelujah_hir_chirho::*;
use sha2::{Digest, Sha256};
pub(super) mod backend_chirho;
#[path = "source_chirho/boundaries_chirho.rs"]
mod boundaries_chirho;
#[path = "source_chirho/cpp_chirho.rs"]
mod cpp_chirho;
mod io_chirho;
#[path = "source_chirho/retained_pragmas_chirho.rs"]
mod retained_pragmas_chirho;
#[path = "source_chirho/wired_chirho.rs"]
mod wired_chirho;
pub(super) use wired_chirho::cons_fixity_chirho;
mod facade_chirho;
mod prelude_scope_chirho;
pub(super) use facade_chirho::routes_chirho as prelude_routes_chirho;
pub(super) use prelude_scope_chirho::exports_chirho as prelude_exports_chirho;

pub(super) const NUM_MODULE_CHIRHO: &str = "GHC.Internal.Num";
pub(super) const INTEGER_MODULE_CHIRHO: &str = "GHC.Internal.Bignum.Integer";
pub(super) const CLASSES_MODULE_CHIRHO: &str = "GHC.Internal.Classes";
pub(super) const BASE_MODULE_CHIRHO: &str = "GHC.Internal.Base";
pub(super) const SHOW_MODULE_CHIRHO: &str = "GHC.Internal.Show";
pub(super) const LICENSE_CHIRHO: &str = include_str!("vendor-chirho/ghc-internal-chirho/LICENSE");

pub(super) struct SourceManifestChirho {
    pub explicit_forall_chirho: bool,
    pub ghc_version_chirho: &'static str,
    pub cpp_chirho: Option<cpp_chirho::SourceCppChirho>,
    pub exports_chirho: Option<&'static str>,
    pub module_chirho: &'static str,
    pub upstream_path_chirho: &'static str,
    pub sha256_chirho: &'static str,
    pub bytes_chirho: &'static str,
    pub spans_chirho: &'static [(usize, usize)],
    pub imports_chirho: &'static str,
    pub primitive_signatures_chirho: bool,
    pub wired_imports_chirho: &'static [WiredNameChirho],
}
const TUPLE_CHIRHO: SourceManifestChirho = SourceManifestChirho {
    explicit_forall_chirho: false,
    ghc_version_chirho: "9.14.1",
    exports_chirho: None,
    cpp_chirho: None,
    module_chirho: "GHC.Internal.Data.Tuple",
    upstream_path_chirho: "libraries/ghc-internal/src/GHC/Internal/Data/Tuple.hs",
    sha256_chirho: "97658f1c5b9be7910c23480641fb8f1aedbdbe96d0e2d68b5c6106aa48e7a7ad",
    bytes_chirho: include_str!("vendor-chirho/ghc-internal-chirho/data-chirho/Tuple.hs"),
    spans_chirho: &[(926, 993), (1039, 1106)],
    imports_chirho: "",
    primitive_signatures_chirho: false,
    wired_imports_chirho: &[],
};
const NUM_CHIRHO: SourceManifestChirho = SourceManifestChirho {
    explicit_forall_chirho: false,
    ghc_version_chirho: "9.14.1",
    exports_chirho: None,
    cpp_chirho: None,
    module_chirho: NUM_MODULE_CHIRHO,
    upstream_path_chirho: "libraries/ghc-internal/src/GHC/Internal/Num.hs",
    sha256_chirho: "a35a0fac5e44dde385bc98024d85a82924dac33c59de0996c9978e4295e4077a",
    bytes_chirho: include_str!("vendor-chirho/ghc-internal-chirho/Num.hs"),
    spans_chirho: &[(1066, 1093), (2395, 3302), (3650, 3993), (4437, 4637)],
    imports_chirho: "import GHC.Internal.Bignum.Integer (Integer, integerAdd, integerSub, integerMul, integerNegate, integerAbs, integerSignum)\nimport GHC.Internal.Classes (eqInt, ltInt, geInt)\nimport GHC.Internal.Base (otherwise)\n",
    primitive_signatures_chirho: false,
    wired_imports_chirho: &[WiredNameChirho::IntChirho],
};
const INTEGER_CHIRHO: SourceManifestChirho = SourceManifestChirho {
    explicit_forall_chirho: false,
    ghc_version_chirho: "9.14.1",
    exports_chirho: None,
    cpp_chirho: None,
    module_chirho: INTEGER_MODULE_CHIRHO,
    upstream_path_chirho: "libraries/ghc-internal/src/GHC/Internal/Bignum/Integer.hs",
    sha256_chirho: "1f8ec2a8e12ecbab7eb0b59f249fae663d8066f2fb14224177a4538653bb17f4",
    bytes_chirho: include_str!("vendor-chirho/ghc-internal-chirho/bignum-chirho/Integer.hs"),
    spans_chirho: &[
        (11199, 11239),
        (11345, 11385),
        (11504, 11544),
        (11654, 11694),
        (11806, 11846),
        (11967, 12007),
        (13387, 13454),
        (13479, 13528),
        (13912, 14060),
        (14257, 14301),
        (15876, 15920),
        (17248, 17292),
        (18887, 18923),
        (19403, 19436),
        (19792, 19828),
    ],
    imports_chirho: "import GHC.Internal.Classes (Eq(..), Ord(..))\n",
    primitive_signatures_chirho: true,
    wired_imports_chirho: WIRED_CLASSES_CHIRHO,
};

const CLASSES_CHIRHO: SourceManifestChirho = SourceManifestChirho {
    explicit_forall_chirho: false,
    ghc_version_chirho: "9.14.1",
    exports_chirho: None,
    cpp_chirho: None,
    module_chirho: CLASSES_MODULE_CHIRHO,
    upstream_path_chirho: "libraries/ghc-internal/src/GHC/Internal/Classes.hs",
    sha256_chirho: "9f07eab1df0c2c9892ba5b8e35236e45868f738cb6a755234a7c49e70fb150cd",
    bytes_chirho: include_str!("vendor-chirho/ghc-internal-chirho/Classes.hs"),
    spans_chirho: &[
        (3542, 3573),
        (6083, 6307),
        (10435, 10491),
        (10607, 10642),
        (14188, 15004),
        (20595, 20723),
        (20889, 20938),
        (21202, 21239),
        (22777, 22882),
    ],
    imports_chirho: "",
    primitive_signatures_chirho: true,
    wired_imports_chirho: WIRED_CLASSES_CHIRHO,
};

const WIRED_CLASSES_CHIRHO: &[WiredNameChirho] = &[
    WiredNameChirho::IntChirho,
    WiredNameChirho::BoolChirho,
    WiredNameChirho::TrueChirho,
    WiredNameChirho::FalseChirho,
    WiredNameChirho::OrderingChirho,
    WiredNameChirho::LessChirho,
    WiredNameChirho::EqualChirho,
    WiredNameChirho::GreaterChirho,
];
const BASE_CHIRHO: SourceManifestChirho = SourceManifestChirho {
    explicit_forall_chirho: true,
    ghc_version_chirho: "9.14.1",
    exports_chirho: None,
    cpp_chirho: None,
    module_chirho: BASE_MODULE_CHIRHO,
    upstream_path_chirho: "libraries/ghc-internal/src/GHC/Internal/Base.hs",
    sha256_chirho: "bc38ea9356f90aeb38298ef1269fbdc2dee433528374948375da112b273a89e2",
    bytes_chirho: include_str!("vendor-chirho/ghc-internal-chirho/Base.hs"),
    spans_chirho: &[
        (7534, 7559),
        (7559, 7590),
        (7621, 7648),
        (30587, 34690),
        (34690, 38363),
        (38363, 38445),
        (41803, 43354),
        (46269, 46402),
        (48672, 48793),
        (61798, 62043),
        (62470, 62534),
        (64541, 64562),
        (66114, 66177),
        (67524, 67592),
        (68045, 68110),
        (72156, 72561),
        (72893, 72915),
        (72952, 72990),
        (73068, 73099),
    ],
    imports_chirho: "",
    primitive_signatures_chirho: true,
    wired_imports_chirho: &[
        WiredNameChirho::IOChirho,
        WiredNameChirho::CharChirho,
        WiredNameChirho::BoolChirho,
        WiredNameChirho::TrueChirho,
    ],
};
const SHOW_CHIRHO: SourceManifestChirho = SourceManifestChirho {
    explicit_forall_chirho: false,
    ghc_version_chirho: "9.14.1",
    exports_chirho: None,
    cpp_chirho: Some(cpp_chirho::SourceCppChirho {
        header_span_chirho: (1045, 1496),
        include_premise_chirho: true,
    }),
    module_chirho: SHOW_MODULE_CHIRHO,
    upstream_path_chirho: "libraries/ghc-internal/src/GHC/Internal/Show.hs",
    sha256_chirho: "b37f6d9d376e837785d207f2cf784daf0a53a04db26723a456c073616512be98",
    bytes_chirho: include_str!("vendor-chirho/ghc-internal-chirho/Show.hs"),
    spans_chirho: &[
        (1855, 1885),
        (3922, 5432),
        (5433, 5647),
        (6810, 6864),
        (12721, 12794),
        (12905, 12961),
        (13071, 13130),
        (13249, 13359),
        (13360, 13425),
        (17263, 17300),
        (18454, 18833),
    ],
    imports_chirho: "import GHC.Internal.Base (String, (++), (.))\nimport GHC.Internal.Num (Num(..))\nimport GHC.Internal.Bignum.Integer (Integer)\n",
    primitive_signatures_chirho: true,
    wired_imports_chirho: &[
        WiredNameChirho::IntChirho,
        WiredNameChirho::CharChirho,
        WiredNameChirho::BoolChirho,
    ],
};

pub(super) fn manifest_chirho(module_chirho: &str) -> Option<&'static SourceManifestChirho> {
    match module_chirho {
        "GHC.Internal.Data.Tuple" => Some(&TUPLE_CHIRHO),
        NUM_MODULE_CHIRHO => Some(&NUM_CHIRHO),
        INTEGER_MODULE_CHIRHO => Some(&INTEGER_CHIRHO),
        CLASSES_MODULE_CHIRHO => Some(&CLASSES_CHIRHO),
        BASE_MODULE_CHIRHO => Some(&BASE_CHIRHO),
        SHOW_MODULE_CHIRHO => Some(&SHOW_CHIRHO),
        _ => io_chirho::manifest_chirho(module_chirho),
    }
}
fn verify_source_chirho(
    bytes_chirho: &str,
    expected_chirho: &str,
    path_chirho: &str,
    version_chirho: &str,
) -> Result<(), NextErrorChirho> {
    if Sha256::digest(bytes_chirho.as_bytes())
        .iter()
        .map(|byte_chirho| format!("{byte_chirho:02x}"))
        .collect::<String>()
        != expected_chirho
    {
        return Err(NextErrorChirho::new_chirho(
            NextErrorKindChirho::UnsupportedChirho,
            format!("GHC {version_chirho} source manifest hash mismatch: {path_chirho}"),
        ));
    }
    Ok(())
}
impl SourceManifestChirho {
    /// Hash the whole unmodified upstream file before selecting declared UTF-8 byte spans.
    #[cfg(test)]
    pub(super) fn source_chirho(&self) -> Result<String, NextErrorChirho> {
        self.render_chirho()
            .map(|rendered_chirho| rendered_chirho.source_chirho)
    }

    pub(super) fn render_chirho(&self) -> Result<RenderedSourceChirho, NextErrorChirho> {
        if self.module_chirho == io_chirho::HANDLE_TEXT_CHIRHO {
            io_chirho::validate_buffer_chirho()?;
        }
        if self.module_chirho == io_chirho::BASE_SYSTEM_IO_CHIRHO {
            io_chirho::validate_relay_chirho()?;
        }
        verify_source_chirho(
            self.bytes_chirho,
            self.sha256_chirho,
            self.upstream_path_chirho,
            self.ghc_version_chirho,
        )?;
        cpp_chirho::validate_chirho(self)?;
        let exports_chirho = self
            .exports_chirho
            .map(|names_chirho| format!(" ({names_chirho})"))
            .unwrap_or_default();
        let forall_chirho = if self.explicit_forall_chirho {
            ", ExplicitForAll"
        } else {
            ""
        };
        let mut source_chirho = format!(
            "{{-# LANGUAGE Haskell2010, NoImplicitPrelude{forall_chirho} #-}}\nmodule {}{} where\n{}",
            self.module_chirho, exports_chirho, self.imports_chirho
        );
        let mut previous_chirho = 0;
        let mut retained_pragmas_chirho = std::collections::BTreeSet::new();
        for &(start_chirho, end_chirho) in self.spans_chirho {
            if start_chirho < previous_chirho || start_chirho >= end_chirho {
                return Err(NextErrorChirho::new_chirho(
                    NextErrorKindChirho::UnsupportedChirho,
                    "invalid source manifest span ordering",
                ));
            }
            let selection_chirho =
                self.bytes_chirho
                    .get(start_chirho..end_chirho)
                    .ok_or_else(|| {
                        NextErrorChirho::new_chirho(
                            NextErrorKindChirho::UnsupportedChirho,
                            "invalid source manifest byte span",
                        )
                    })?;
            if self.primitive_signatures_chirho
                && selection_chirho.lines().count() == 1
                && selection_chirho.contains("::")
            {
                backend_chirho::validate_signature_span_chirho(
                    self.module_chirho,
                    self.bytes_chirho,
                    start_chirho,
                    end_chirho,
                )?;
            } else {
                boundaries_chirho::validate_chirho(self.bytes_chirho, start_chirho, end_chirho)?;
            }
            retained_pragmas_chirho.extend(retained_pragmas_chirho::within_group_chirho(
                selection_chirho,
                source_chirho.len(),
            )?);
            source_chirho.push_str(selection_chirho);
            source_chirho.push('\n');
            previous_chirho = end_chirho;
        }
        Ok(RenderedSourceChirho {
            source_chirho,
            retained_pragmas_chirho,
        })
    }
}

pub(super) struct RenderedSourceChirho {
    pub source_chirho: String,
    pub retained_pragmas_chirho: std::collections::BTreeSet<(usize, usize)>,
}

#[cfg(test)]
mod defaulting_tests_chirho;
#[cfg(test)]
mod integer_tests_chirho;
#[cfg(test)]
mod tests_chirho;

#[cfg(test)]
mod prelude_tests_chirho;

#[cfg(test)]
mod comparison_tests_chirho;
