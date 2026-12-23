// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Imports and exports, and the entity strings of foreign declarations (`mkModuleImpExp`,
//! `checkImportDecl`, `mkImport` and `parseCImport` in GHC's `PostProcess.hs`).
//! workflow: next-pipeline-chirho/front-end-chirho/parse-chirho (modules)

use haskelujah_flags_chirho::extension_chirho::ExtensionChirho;
use haskelujah_span_chirho::SpanChirho;
use haskelujah_syntax_chirho::hs_chirho::{
    CCallConvChirho, CImportSpecChirho, ForeignDeclChirho, HsTextChirho, IEChirho,
    IEWrappedNameChirho, ImportLevelChirho, ImportQualifiedChirho, LChirho, LIEChirho,
    LIEWrappedNameChirho, NameSpaceChirho, PsChirho, RdrNameChirho, SafetyChirho, SymbolChirho,
    WarningTxtChirho,
};

use super::super::ambiguous_chirho::{LNameChirho, LSigTypeChirho};
use super::super::message_chirho::{PResultChirho, PsErrorChirho};
use super::super::state_chirho::PStateChirho;

/// One name between the parentheses of `T(..)`: `ImpExpQcSpec`.
pub enum SubItemChirho {
    NameChirho(IEWrappedNameChirho<PsChirho>),
    /// `..`.
    WildcardChirho,
}

/// What stands after a name in an import or export: `ImpExpSubSpec`.
pub enum SubSpecChirho {
    AbsentChirho,
    AllChirho,
    ListChirho(Vec<LIEWrappedNameChirho<PsChirho>>),
    /// Names with a `..` before the one of this number.
    AllWithChirho(usize, Vec<LIEWrappedNameChirho<PsChirho>>),
}

/// `mkImpExpSubSpec`.
pub fn sub_spec_chirho(items_chirho: Vec<LChirho<SubItemChirho>>) -> SubSpecChirho {
    let count_chirho = items_chirho.len();
    let mut names_chirho = Vec::with_capacity(count_chirho);
    let mut wildcard_chirho = None;
    for (index_chirho, item_chirho) in items_chirho.into_iter().enumerate() {
        match item_chirho.node_chirho {
            SubItemChirho::NameChirho(name_chirho) => {
                names_chirho.push(LChirho::new_chirho(item_chirho.span_chirho, name_chirho));
            }
            SubItemChirho::WildcardChirho => {
                wildcard_chirho.get_or_insert(index_chirho);
            }
        }
    }
    match wildcard_chirho {
        None => SubSpecChirho::ListChirho(names_chirho),
        Some(_) if count_chirho == 1 => SubSpecChirho::AllChirho,
        Some(index_chirho) => SubSpecChirho::AllWithChirho(index_chirho, names_chirho),
    }
}

/// `mkModuleImpExp`.
pub fn import_export_chirho(
    p_chirho: &mut PStateChirho<'_>,
    warning_chirho: Option<LChirho<WarningTxtChirho>>,
    name_chirho: LIEWrappedNameChirho<PsChirho>,
    items_chirho: SubSpecChirho,
) -> PResultChirho<IEChirho<PsChirho>> {
    let at_chirho = name_chirho.span_chirho;
    let rdr_name_chirho = name_chirho.node_chirho.name_chirho().node_chirho;
    if rdr_name_chirho.space_chirho().is_var_chirho() {
        if matches!(items_chirho, SubSpecChirho::AbsentChirho) {
            // A variable stands alone, whatever word stood before it.
            return Ok(IEChirho::IEVarChirho(warning_chirho, name_chirho));
        }
        return p_chirho.fatal_about_chirho(
            at_chirho,
            PsErrorChirho::PsErrVarForTyConChirho,
            rdr_name_chirho.text_chirho(),
        );
    }
    Ok(match items_chirho {
        SubSpecChirho::AbsentChirho => IEChirho::IEThingAbsChirho(warning_chirho, name_chirho),
        SubSpecChirho::AllChirho => IEChirho::IEThingAllChirho(warning_chirho, name_chirho),
        SubSpecChirho::ListChirho(with_chirho) => IEChirho::IEThingWithChirho {
            warning_chirho,
            name_chirho,
            wildcard_chirho: None,
            with_chirho,
        },
        SubSpecChirho::AllWithChirho(index_chirho, with_chirho) => {
            if !p_chirho.on_chirho(ExtensionChirho::PatternSynonymsChirho) {
                return p_chirho
                    .fatal_chirho(at_chirho, PsErrorChirho::PsErrIllegalPatSynExportChirho);
            }
            IEChirho::IEThingWithChirho {
                warning_chirho,
                name_chirho,
                wildcard_chirho: Some(index_chirho),
                with_chirho,
            }
        }
    })
}

/// `requireExplicitNamespaces`: `type` or `data` before a name, at the place given.
pub fn require_explicit_namespaces_chirho(p_chirho: &mut PStateChirho<'_>, at_chirho: SpanChirho) {
    if !p_chirho.on_chirho(ExtensionChirho::ExplicitNamespacesChirho) {
        p_chirho.error_chirho(
            at_chirho,
            PsErrorChirho::PsErrIllegalExplicitNamespaceChirho,
        );
    }
}

/// `mkTypeImpExp`: `type (+)`.
pub fn type_item_chirho(
    p_chirho: &mut PStateChirho<'_>,
    word_chirho: SpanChirho,
    name_chirho: LNameChirho,
) -> IEWrappedNameChirho<PsChirho> {
    require_explicit_namespaces_chirho(p_chirho, word_chirho);
    IEWrappedNameChirho::IETypeChirho(
        name_chirho.map_chirho(|name_chirho| {
            name_chirho.in_space_chirho(NameSpaceChirho::TcClsNameChirho)
        }),
    )
}

/// `mkDataImpExp`: `data P`.
pub fn data_item_chirho(
    p_chirho: &mut PStateChirho<'_>,
    word_chirho: SpanChirho,
    name_chirho: LNameChirho,
) -> IEWrappedNameChirho<PsChirho> {
    require_explicit_namespaces_chirho(p_chirho, word_chirho);
    IEWrappedNameChirho::IEDataChirho(name_chirho)
}

/// `checkImportSpec`: an import bundles no names with a `..`.
pub fn check_import_spec_chirho(
    p_chirho: &mut PStateChirho<'_>,
    items_chirho: &[LIEChirho<PsChirho>],
) -> PResultChirho<()> {
    for item_chirho in items_chirho {
        if let IEChirho::IEThingWithChirho {
            wildcard_chirho: Some(_),
            ..
        } = item_chirho.node_chirho
        {
            return p_chirho.fatal_chirho(
                item_chirho.span_chirho,
                PsErrorChirho::PsErrIllegalImportBundleFormChirho,
            );
        }
    }
    Ok(())
}

/// `importDeclQualifiedStyle`, with the check that `qualified` may stand where it does.
pub fn import_qualified_chirho(
    p_chirho: &mut PStateChirho<'_>,
    before_chirho: Option<SpanChirho>,
    after_chirho: Option<SpanChirho>,
) -> ImportQualifiedChirho {
    if let Some(at_chirho) = after_chirho {
        if !p_chirho.on_chirho(ExtensionChirho::ImportQualifiedPostChirho) {
            p_chirho.error_chirho(at_chirho, PsErrorChirho::PsErrImportPostQualifiedChirho);
        }
        if before_chirho.is_some() {
            p_chirho.error_chirho(at_chirho, PsErrorChirho::PsErrImportQualifiedTwiceChirho);
        }
        return ImportQualifiedChirho::QualifiedPostChirho;
    }
    match before_chirho {
        Some(_) => ImportQualifiedChirho::QualifiedPreChirho,
        None => ImportQualifiedChirho::NotQualifiedChirho,
    }
}

/// `importDeclLevelStyle`.
pub fn import_level_chirho(
    p_chirho: &mut PStateChirho<'_>,
    before_chirho: Option<LChirho<ImportLevelChirho>>,
    after_chirho: Option<LChirho<ImportLevelChirho>>,
) -> ImportLevelChirho {
    if let (Some(_), Some(after_chirho)) = (&before_chirho, &after_chirho) {
        p_chirho.error_chirho(
            after_chirho.span_chirho,
            PsErrorChirho::PsErrSpliceOrQuoteTwiceChirho,
        );
    }
    after_chirho
        .or(before_chirho)
        .map_or(ImportLevelChirho::NormalLevelChirho, |level_chirho| {
            level_chirho.node_chirho
        })
}

/// `looksLikePackageName`: words of letters and digits joined by hyphens, each with a
/// letter in it.
pub fn looks_like_package_name_chirho(text_chirho: &str) -> bool {
    text_chirho.split('-').all(|word_chirho| {
        !word_chirho.is_empty()
            && word_chirho.chars().all(char::is_alphanumeric)
            && !word_chirho
                .chars()
                .all(|c_chirho| c_chirho.is_ascii_digit())
    })
}

/// The entity string, the name and the type of a foreign declaration.
pub type ForeignSpecChirho = (LChirho<HsTextChirho>, LNameChirho, LSigTypeChirho);

/// `mkImport`.
pub fn foreign_import_chirho(
    p_chirho: &mut PStateChirho<'_>,
    convention_chirho: LChirho<CCallConvChirho>,
    safety_chirho: LChirho<SafetyChirho>,
    (entity_chirho, name_chirho, type_chirho): ForeignSpecChirho,
) -> PResultChirho<ForeignDeclChirho<PsChirho>> {
    use CCallConvChirho as C;
    let text_chirho = entity_chirho.node_chirho.lossy_chirho();
    let (header_chirho, spec_chirho) = match convention_chirho.node_chirho {
        C::PrimCallChirho | C::JavaScriptCallChirho => {
            let name_chirho = if text_chirho.is_empty() {
                external_name_chirho(name_chirho.node_chirho)
            } else {
                text_chirho.as_str().into()
            };
            let function_chirho = CImportSpecChirho::CFunctionChirho {
                name_chirho,
                is_function_chirho: true,
            };
            (None, function_chirho)
        }
        C::CCallChirho | C::CApiChirho | C::StdCallChirho => {
            let parsed_chirho = parse_c_import_chirho(
                convention_chirho.node_chirho,
                external_name_chirho(name_chirho.node_chirho),
                &text_chirho,
            );
            let Some(parsed_chirho) = parsed_chirho else {
                return p_chirho.fatal_about_chirho(
                    entity_chirho.span_chirho,
                    PsErrorChirho::PsErrMalformedEntityStringChirho,
                    text_chirho,
                );
            };
            if convention_chirho.node_chirho == C::CApiChirho
                && parsed_chirho.1 == CImportSpecChirho::CWrapperChirho
            {
                return p_chirho.fatal_chirho(
                    entity_chirho.span_chirho,
                    PsErrorChirho::PsErrInvalidCApiImportChirho,
                );
            }
            parsed_chirho
        }
    };
    Ok(ForeignDeclChirho::ForeignImportChirho {
        name_chirho,
        type_chirho,
        convention_chirho,
        safety_chirho,
        header_chirho,
        spec_chirho,
    })
}

/// `mkExport`.
pub fn foreign_export_chirho(
    convention_chirho: LChirho<CCallConvChirho>,
    (entity_chirho, name_chirho, type_chirho): ForeignSpecChirho,
) -> ForeignDeclChirho<PsChirho> {
    let text_chirho = entity_chirho.node_chirho.lossy_chirho();
    ForeignDeclChirho::ForeignExportChirho {
        name_chirho,
        type_chirho,
        convention_chirho,
        entity_chirho: if text_chirho.is_empty() {
            external_name_chirho(name_chirho.node_chirho)
        } else {
            text_chirho.as_str().into()
        },
    }
}

/// `mkExtName`: a foreign thing without a name of its own has the Haskell one.
fn external_name_chirho(name_chirho: RdrNameChirho) -> SymbolChirho {
    name_chirho.occ_chirho().text_chirho
}

/// `parseCImport`: `static header.h &name`, `dynamic`, `wrapper`. GHC reads the string in
/// every way it can be read and takes the first that uses all of it: a name alone is a
/// name, and with a second word before it the first is the header.
fn parse_c_import_chirho(
    convention_chirho: CCallConvChirho,
    name_chirho: SymbolChirho,
    entity_chirho: &str,
) -> Option<(Option<SymbolChirho>, CImportSpecChirho)> {
    let entity_chirho = entity_chirho.trim();
    match entity_chirho {
        "dynamic" => return Some((None, CImportSpecChirho::DynamicChirho)),
        "wrapper" => return Some((None, CImportSpecChirho::CWrapperChirho)),
        _ => {}
    }
    // `static` may also be read as a name or a header, when nothing else fits.
    let after_static_chirho = entity_chirho.strip_prefix("static").filter(|rest_chirho| {
        !rest_chirho
            .chars()
            .next()
            .is_some_and(is_name_character_chirho)
    });
    after_static_chirho
        .map(str::trim_start)
        .into_iter()
        .chain([entity_chirho])
        .find_map(|text_chirho| {
            if let Some(target_chirho) =
                c_target_chirho(convention_chirho, name_chirho, text_chirho)
            {
                return Some((None, target_chirho));
            }
            let header_end_chirho = text_chirho
                .find(char::is_whitespace)
                .unwrap_or(text_chirho.len());
            let (header_chirho, rest_chirho) = text_chirho.split_at(header_end_chirho);
            if header_chirho.is_empty() {
                return None;
            }
            let target_chirho =
                c_target_chirho(convention_chirho, name_chirho, rest_chirho.trim_start())?;
            Some((Some(header_chirho.into()), target_chirho))
        })
}

/// `&name`, `name` or nothing, and under `capi` also `value name`.
fn c_target_chirho(
    convention_chirho: CCallConvChirho,
    name_chirho: SymbolChirho,
    text_chirho: &str,
) -> Option<CImportSpecChirho> {
    let named_chirho = |text_chirho: &str| {
        if text_chirho.is_empty() {
            return Some(name_chirho);
        }
        let first_chirho = text_chirho.chars().next()?;
        ((first_chirho.is_alphabetic() || first_chirho == '_')
            && text_chirho.chars().all(is_name_character_chirho))
        .then(|| text_chirho.into())
    };
    if let Some(label_chirho) = text_chirho.strip_prefix('&') {
        return named_chirho(label_chirho.trim_start()).map(CImportSpecChirho::CLabelChirho);
    }
    if convention_chirho == CCallConvChirho::CApiChirho
        && let Some(value_chirho) = text_chirho.strip_prefix("value")
        && !value_chirho
            .chars()
            .next()
            .is_some_and(is_name_character_chirho)
        && let Some(name_chirho) = named_chirho(value_chirho.trim_start())
    {
        return Some(CImportSpecChirho::CFunctionChirho {
            name_chirho,
            is_function_chirho: false,
        });
    }
    named_chirho(text_chirho).map(|name_chirho| CImportSpecChirho::CFunctionChirho {
        name_chirho,
        is_function_chirho: true,
    })
}

/// `id_char`.
fn is_name_character_chirho(c_chirho: char) -> bool {
    c_chirho.is_alphanumeric() || c_chirho == '_'
}
