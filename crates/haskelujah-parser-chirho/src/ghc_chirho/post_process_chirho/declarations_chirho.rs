// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Declarations of types, classes and instances, put together from what the grammar reads
//! (`mkTyData`, `mkClassDecl`, `mkFamDecl`, `mkGadtDecl` and their relatives in GHC's
//! `PostProcess.hs`).
//! workflow: next-pipeline-chirho/front-end-chirho/parse-chirho (declarations)

use haskelujah_flags_chirho::extension_chirho::ExtensionChirho;
use haskelujah_span_chirho::SpanChirho;
use haskelujah_syntax_chirho::hs_chirho::{
    CTypeChirho, ClassDeclChirho, ConDeclChirho, DataDefnConsChirho, FamEqnChirho,
    FamilyDeclChirho, FamilyInfoChirho, FamilyResultSigChirho, FunDepChirho, HsConDeclFieldChirho,
    HsConDeclGADTDetailsChirho, HsConDeclH98DetailsChirho, HsDataDefnChirho, HsDeclChirho,
    HsDerivingClauseChirho, HsExprChirho, HsMultAnnChirho, HsOuterFamEqnTyVarBndrsChirho,
    HsTypeChirho, HsTypePsExtChirho, HsUntypedSpliceChirho, InjectivityAnnChirho, InstDeclChirho,
    LChirho, LConDeclChirho, LHsKindChirho, NameSpaceChirho, NewOrDataChirho, PsChirho,
    RdrNameChirho, RoleAnnotDeclChirho, RoleChirho, SpecificityChirho, SpliceDeclChirho,
    SpliceDecorationChirho, StandaloneKindSigChirho, SymbolChirho, TopLevelFlagChirho,
    TyClDeclChirho, TyFamInstEqnChirho, cover_chirho,
};

use super::super::ambiguous_chirho::{
    LBinderChirho, LContextChirho, LDeclChirho, LExprChirho, LNameChirho, LSigTypeChirho,
    LTypeChirho,
};
use super::super::message_chirho::{PResultChirho, PsErrorChirho};
use super::super::state_chirho::PStateChirho;
use super::bindings_chirho::{class_op_sigs_chirho, cv_binds_and_sigs_chirho};
use super::types_chirho::{
    HeaderChirho, check_ty_cl_hdr_chirho, check_ty_vars_chirho, is_record_type_chirho,
    split_function_type_chirho, split_gadt_type_chirho,
};

/// `context => T a b`.
pub type ContextAndHeadChirho = (Option<LContextChirho>, LTypeChirho);
pub type FamilyBindersChirho = HsOuterFamEqnTyVarBndrsChirho<PsChirho>;
pub type DerivingChirho = Vec<LChirho<HsDerivingClauseChirho<PsChirho>>>;
/// `= C1 | C2` with the clauses after it, or the GADT form.
pub struct DataBodyChirho {
    pub kind_chirho: Option<LHsKindChirho<PsChirho>>,
    pub constructors_chirho: Vec<LConDeclChirho<PsChirho>>,
    pub deriving_chirho: DerivingChirho,
}
/// What stands after the head of a type family: its result and which arguments the result
/// determines.
pub type FamilyResultChirho = (
    LChirho<FamilyResultSigChirho<PsChirho>>,
    Option<LChirho<InjectivityAnnChirho<PsChirho>>>,
);

/// `mkClassDecl`.
pub fn class_decl_chirho(
    p_chirho: &mut PStateChirho<'_>,
    (context_chirho, head_chirho): ContextAndHeadChirho,
    fundeps_chirho: Vec<LChirho<FunDepChirho<PsChirho>>>,
    body_chirho: Vec<LDeclChirho>,
) -> PResultChirho<TyClDeclChirho<PsChirho>> {
    let body_chirho = cv_binds_and_sigs_chirho(p_chirho, body_chirho);
    let HeaderChirho {
        name_chirho,
        arguments_chirho,
        fixity_chirho,
    } = check_ty_cl_hdr_chirho(p_chirho, true, head_chirho)?;
    Ok(TyClDeclChirho::ClassDeclChirho(ClassDeclChirho {
        ext_chirho: (),
        context_chirho,
        name_chirho,
        ty_vars_chirho: check_ty_vars_chirho(p_chirho, name_chirho, arguments_chirho)?,
        fixity_chirho,
        fundeps_chirho,
        signatures_chirho: class_op_sigs_chirho(body_chirho.signatures_chirho),
        methods_chirho: body_chirho.binds_chirho,
        families_chirho: body_chirho.families_chirho,
        family_defaults_chirho: body_chirho.type_instances_chirho,
    }))
}

/// `data`, `newtype` or `type data`.
#[derive(Clone, Copy)]
pub struct DataKindChirho {
    pub new_or_data_chirho: NewOrDataChirho,
    pub is_type_data_chirho: bool,
}

/// `mkTyData`.
pub fn data_decl_chirho(
    p_chirho: &mut PStateChirho<'_>,
    at_chirho: SpanChirho,
    kind_chirho: DataKindChirho,
    c_type_chirho: Option<LChirho<CTypeChirho>>,
    (context_chirho, head_chirho): ContextAndHeadChirho,
    body_chirho: DataBodyChirho,
) -> PResultChirho<TyClDeclChirho<PsChirho>> {
    let HeaderChirho {
        name_chirho,
        arguments_chirho,
        fixity_chirho,
    } = check_ty_cl_hdr_chirho(p_chirho, false, head_chirho)?;
    let ty_vars_chirho = check_ty_vars_chirho(p_chirho, name_chirho, arguments_chirho)?;
    Ok(TyClDeclChirho::DataDeclChirho {
        ext_chirho: (),
        name_chirho,
        ty_vars_chirho,
        fixity_chirho,
        definition_chirho: data_definition_chirho(
            p_chirho,
            at_chirho,
            kind_chirho,
            c_type_chirho,
            context_chirho,
            body_chirho,
        )?,
    })
}

/// `checkNewOrData` and `mkDataDefn`.
fn data_definition_chirho(
    p_chirho: &mut PStateChirho<'_>,
    at_chirho: SpanChirho,
    kind_chirho: DataKindChirho,
    c_type_chirho: Option<LChirho<CTypeChirho>>,
    context_chirho: Option<LContextChirho>,
    body_chirho: DataBodyChirho,
) -> PResultChirho<HsDataDefnChirho<PsChirho>> {
    let mut constructors_chirho = body_chirho.constructors_chirho;
    let constructors_chirho = match kind_chirho.new_or_data_chirho {
        NewOrDataChirho::NewTypeChirho => {
            let only_chirho = constructors_chirho.pop();
            match only_chirho {
                Some(constructor_chirho) if constructors_chirho.is_empty() => {
                    DataDefnConsChirho::NewTypeConChirho(constructor_chirho)
                }
                _ => {
                    return p_chirho
                        .fatal_chirho(at_chirho, PsErrorChirho::PsErrMultipleConForNewtypeChirho);
                }
            }
        }
        NewOrDataChirho::DataTypeChirho => {
            if kind_chirho.is_type_data_chirho {
                constructors_chirho
                    .iter_mut()
                    .for_each(promote_constructor_chirho);
            }
            DataDefnConsChirho::DataTypeConsChirho {
                is_type_data_chirho: kind_chirho.is_type_data_chirho,
                constructors_chirho,
            }
        }
    };
    if let Some(context_chirho) = &context_chirho
        && !p_chirho.on_chirho(ExtensionChirho::DatatypeContextsChirho)
    {
        p_chirho.error_chirho(
            context_chirho.span_chirho,
            PsErrorChirho::PsErrIllegalDataTypeContextChirho,
        );
    }
    Ok(HsDataDefnChirho {
        context_chirho,
        c_type_chirho,
        kind_chirho: body_chirho.kind_chirho,
        constructors_chirho,
        deriving_chirho: body_chirho.deriving_chirho,
    })
}

/// The constructors of `type data` are types.
fn promote_constructor_chirho(constructor_chirho: &mut LConDeclChirho<PsChirho>) {
    let names_chirho = match &mut constructor_chirho.node_chirho {
        ConDeclChirho::ConDeclGADTChirho { names_chirho, .. } => names_chirho.as_mut_slice(),
        ConDeclChirho::ConDeclH98Chirho { name_chirho, .. } => std::slice::from_mut(name_chirho),
    };
    for name_chirho in names_chirho {
        if matches!(
            name_chirho.node_chirho,
            RdrNameChirho::UnqualChirho(_) | RdrNameChirho::QualChirho(..)
        ) {
            name_chirho.node_chirho = name_chirho
                .node_chirho
                .in_space_chirho(NameSpaceChirho::TcClsNameChirho);
        }
    }
}

/// `mkTySynonym`.
pub fn synonym_chirho(
    p_chirho: &mut PStateChirho<'_>,
    head_chirho: LTypeChirho,
    rhs_chirho: LTypeChirho,
) -> PResultChirho<TyClDeclChirho<PsChirho>> {
    let HeaderChirho {
        name_chirho,
        arguments_chirho,
        fixity_chirho,
    } = check_ty_cl_hdr_chirho(p_chirho, false, head_chirho)?;
    Ok(TyClDeclChirho::SynDeclChirho {
        ext_chirho: (),
        name_chirho,
        ty_vars_chirho: check_ty_vars_chirho(p_chirho, name_chirho, arguments_chirho)?,
        fixity_chirho,
        rhs_chirho,
    })
}

/// `mkFamDecl`.
pub fn family_decl_chirho(
    p_chirho: &mut PStateChirho<'_>,
    info_chirho: FamilyInfoChirho<PsChirho>,
    top_level_chirho: TopLevelFlagChirho,
    head_chirho: LTypeChirho,
    (result_chirho, injectivity_chirho): FamilyResultChirho,
) -> PResultChirho<TyClDeclChirho<PsChirho>> {
    let HeaderChirho {
        name_chirho,
        arguments_chirho,
        fixity_chirho,
    } = check_ty_cl_hdr_chirho(p_chirho, false, head_chirho)?;
    Ok(TyClDeclChirho::FamDeclChirho(FamilyDeclChirho {
        info_chirho,
        top_level_chirho,
        name_chirho,
        ty_vars_chirho: check_ty_vars_chirho(p_chirho, name_chirho, arguments_chirho)?,
        fixity_chirho,
        result_chirho,
        injectivity_chirho,
    }))
}

/// `mkTyFamInstEqn`: `forall a. F a = rhs`.
pub fn family_equation_chirho(
    p_chirho: &mut PStateChirho<'_>,
    binders_chirho: FamilyBindersChirho,
    lhs_chirho: LTypeChirho,
    rhs_chirho: LTypeChirho,
) -> PResultChirho<TyFamInstEqnChirho<PsChirho>> {
    let HeaderChirho {
        name_chirho,
        arguments_chirho,
        fixity_chirho,
    } = check_ty_cl_hdr_chirho(p_chirho, false, lhs_chirho)?;
    Ok(FamEqnChirho {
        ext_chirho: (),
        tycon_chirho: name_chirho,
        binders_chirho,
        patterns_chirho: arguments_chirho,
        fixity_chirho,
        rhs_chirho,
    })
}

/// The place of an instance whose constructors are written as signatures. GHC leaves the kind
/// out of it, which matters where nothing comes after the kind.
pub fn gadt_instance_place_chirho(parts_chirho: [SpanChirho; 4]) -> SpanChirho {
    parts_chirho
        .into_iter()
        .fold(SpanChirho::DUMMY_CHIRHO, cover_chirho)
}

/// `mkDataFamInst`.
pub fn data_instance_chirho(
    p_chirho: &mut PStateChirho<'_>,
    at_chirho: SpanChirho,
    new_or_data_chirho: NewOrDataChirho,
    c_type_chirho: Option<LChirho<CTypeChirho>>,
    (binders_chirho, (context_chirho, head_chirho)): (FamilyBindersChirho, ContextAndHeadChirho),
    body_chirho: DataBodyChirho,
) -> PResultChirho<LChirho<InstDeclChirho<PsChirho>>> {
    let HeaderChirho {
        name_chirho,
        arguments_chirho,
        fixity_chirho,
    } = check_ty_cl_hdr_chirho(p_chirho, false, head_chirho)?;
    let kind_chirho = DataKindChirho {
        new_or_data_chirho,
        is_type_data_chirho: false,
    };
    let instance_chirho = InstDeclChirho::DataFamInstDChirho(FamEqnChirho {
        ext_chirho: (),
        tycon_chirho: name_chirho,
        binders_chirho,
        patterns_chirho: arguments_chirho,
        fixity_chirho,
        rhs_chirho: data_definition_chirho(
            p_chirho,
            at_chirho,
            kind_chirho,
            c_type_chirho,
            context_chirho,
            body_chirho,
        )?,
    });
    Ok(LChirho::new_chirho(at_chirho, instance_chirho))
}

/// `mkStandaloneKindSig`.
pub fn kind_signature_chirho(
    p_chirho: &mut PStateChirho<'_>,
    names_chirho: LChirho<Vec<LNameChirho>>,
    kind_chirho: LSigTypeChirho,
) -> PResultChirho<HsDeclChirho<PsChirho>> {
    for name_chirho in &names_chirho.node_chirho {
        if !name_chirho.node_chirho.is_unqual_chirho()
            || !name_chirho.node_chirho.is_type_con_chirho()
        {
            return p_chirho.fatal_chirho(
                name_chirho.span_chirho,
                PsErrorChirho::PsErrUnexpectedQualifiedConstructorChirho,
            );
        }
    }
    let &[name_chirho] = names_chirho.node_chirho.as_slice() else {
        return p_chirho.fatal_chirho(
            names_chirho.span_chirho,
            PsErrorChirho::PsErrMultipleNamesInStandaloneKindSignatureChirho,
        );
    };
    Ok(HsDeclChirho::KindSigDChirho(StandaloneKindSigChirho {
        name_chirho,
        kind_chirho,
    }))
}

/// `mkRoleAnnotDecl`.
pub fn role_annotation_chirho(
    p_chirho: &mut PStateChirho<'_>,
    name_chirho: LNameChirho,
    roles_chirho: Vec<LChirho<Option<SymbolChirho>>>,
) -> PResultChirho<HsDeclChirho<PsChirho>> {
    let mut known_chirho = Vec::with_capacity(roles_chirho.len());
    for role_chirho in roles_chirho {
        let found_chirho = match role_chirho.node_chirho.map(SymbolChirho::text_chirho) {
            None => None,
            Some("nominal") => Some(RoleChirho::NominalChirho),
            Some("representational") => Some(RoleChirho::RepresentationalChirho),
            Some("phantom") => Some(RoleChirho::PhantomChirho),
            Some(other_chirho) => {
                return p_chirho.fatal_about_chirho(
                    role_chirho.span_chirho,
                    PsErrorChirho::PsErrIllegalRoleNameChirho,
                    other_chirho,
                );
            }
        };
        known_chirho.push(LChirho::new_chirho(role_chirho.span_chirho, found_chirho));
    }
    Ok(HsDeclChirho::RoleAnnotDChirho(RoleAnnotDeclChirho {
        name_chirho,
        roles_chirho: known_chirho,
    }))
}

/// `mkSpliceDecl`: an expression where a declaration stands is a splice, `$` or not.
pub fn splice_decl_chirho(expression_chirho: LExprChirho) -> LDeclChirho {
    let at_chirho = expression_chirho.span_chirho;
    let (splice_chirho, decoration_chirho) = match expression_chirho.node_chirho {
        HsExprChirho::HsUntypedSpliceChirho((), splice_chirho) => {
            (splice_chirho, SpliceDecorationChirho::DollarSpliceChirho)
        }
        other_chirho => (
            HsUntypedSpliceChirho::HsUntypedSpliceExprChirho(LChirho::boxed_chirho(
                at_chirho,
                other_chirho,
            )),
            SpliceDecorationChirho::BareSpliceChirho,
        ),
    };
    LChirho::new_chirho(
        at_chirho,
        HsDeclChirho::SpliceDChirho(SpliceDeclChirho {
            splice_chirho: LChirho::new_chirho(at_chirho, splice_chirho),
            decoration_chirho,
        }),
    )
}

/// `mkConDeclH98`.
pub fn con_decl_h98_chirho(
    name_chirho: LNameChirho,
    forall_chirho: Option<Vec<LBinderChirho<SpecificityChirho>>>,
    context_chirho: Option<LContextChirho>,
    args_chirho: HsConDeclH98DetailsChirho<PsChirho>,
) -> ConDeclChirho<PsChirho> {
    ConDeclChirho::ConDeclH98Chirho {
        name_chirho,
        forall_chirho: forall_chirho.is_some(),
        existentials_chirho: forall_chirho.unwrap_or_default(),
        context_chirho,
        args_chirho,
    }
}

/// `mkGadtDecl`: `C1, C2 :: forall a. Ctx => t1 -> T a`.
pub fn gadt_decl_chirho(
    p_chirho: &mut PStateChirho<'_>,
    names_chirho: Vec<LNameChirho>,
    type_chirho: LSigTypeChirho,
) -> ConDeclChirho<PsChirho> {
    let whole_chirho = split_gadt_type_chirho(type_chirho);
    let (args_chirho, result_chirho) = gadt_arguments_chirho(p_chirho, whole_chirho.body_chirho);
    ConDeclChirho::ConDeclGADTChirho {
        names_chirho,
        outer_binders_chirho: whole_chirho.outer_binders_chirho,
        inner_binders_chirho: whole_chirho.inner_binders_chirho,
        context_chirho: whole_chirho.context_chirho,
        args_chirho,
        result_chirho,
    }
}

fn gadt_arguments_chirho(
    p_chirho: &mut PStateChirho<'_>,
    body_chirho: LTypeChirho,
) -> (HsConDeclGADTDetailsChirho<PsChirho>, LTypeChirho) {
    let at_chirho = body_chirho.span_chirho;
    match body_chirho.node_chirho {
        HsTypeChirho::HsFunTyChirho(multiplicity_chirho, record_chirho, result_chirho)
            if is_record_type_chirho(&record_chirho) =>
        {
            if !matches!(multiplicity_chirho, HsMultAnnChirho::HsUnannotatedChirho) {
                p_chirho.error_chirho(
                    at_chirho,
                    PsErrorChirho::PsErrIllegalGadtRecordMultiplicityChirho,
                );
            }
            let record_at_chirho = record_chirho.span_chirho;
            let fields_chirho = match record_chirho.node_chirho {
                HsTypeChirho::XHsTypeChirho(HsTypePsExtChirho::HsRecTyChirho(fields_chirho)) => {
                    fields_chirho
                }
                _ => Vec::new(),
            };
            (
                HsConDeclGADTDetailsChirho::RecConGADTChirho(LChirho::new_chirho(
                    record_at_chirho,
                    fields_chirho,
                )),
                result_chirho,
            )
        }
        other_chirho => {
            let (arguments_chirho, result_chirho): (Vec<HsConDeclFieldChirho<PsChirho>>, _) =
                split_function_type_chirho(LChirho::boxed_chirho(at_chirho, other_chirho));
            (
                HsConDeclGADTDetailsChirho::PrefixConGADTChirho(arguments_chirho),
                result_chirho,
            )
        }
    }
}
