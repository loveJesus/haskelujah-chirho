// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Types and what is first read as a type: contexts, the heads of declarations with their
//! variables, and constructors being declared (`DisambTD`, `checkContext`, `checkTyClHdr`,
//! `checkTyVars` and their relatives in GHC's `PostProcess.hs`).
//! workflow: next-pipeline-chirho/front-end-chirho/parse-chirho (types)

use haskelujah_flags_chirho::extension_chirho::ExtensionChirho;
use haskelujah_span_chirho::{ByteOffsetChirho, SpanChirho};
use haskelujah_syntax_chirho::hs_chirho::{
    BoxityChirho, HsArgChirho, HsBangChirho, HsBndrVarChirho, HsBndrVisChirho,
    HsConDeclFieldChirho, HsConDeclH98DetailsChirho, HsConDetailsChirho, HsForAllTelescopeChirho,
    HsMultAnnChirho, HsOuterSigTyVarBndrsChirho, HsOuterTyVarBndrsChirho, HsSigTypeChirho,
    HsTupleSortChirho, HsTyLitChirho, HsTyVarBndrChirho, HsTypeChirho, HsTypePsExtChirho,
    HsWildCardBndrsChirho, INTERNAL_UNIT_CHIRHO, LChirho, LHsQTyVarsChirho, LHsSigWcTypeChirho,
    LHsTypeArgChirho, LHsWcTypeChirho, LexicalFixityChirho, ModuleChirho, NameSpaceChirho,
    OccNameChirho, PromotionFlagChirho, PsChirho, RdrNameChirho, SpecificityChirho,
    SrcStrictnessChirho, SrcUnpackednessChirho, WiredThingChirho, cover_chirho,
};
use num_bigint::BigInt;

use super::super::ambiguous_chirho::{
    LBinderChirho, LContextChirho, LNameChirho, LSigTypeChirho, LTypeChirho, LTypeTreeChirho,
    TelescopeChirho, TypeTreeChirho,
};
use super::super::message_chirho::{PResultChirho, PsErrorChirho};
use super::super::state_chirho::PStateChirho;

/// `mkHsWildCardBndrs`.
pub fn wc_type_chirho(type_chirho: LTypeChirho) -> LHsWcTypeChirho<PsChirho> {
    HsWildCardBndrsChirho {
        ext_chirho: (),
        body_chirho: type_chirho,
    }
}

/// `hsTypeToHsSigType`: an outermost `forall a.` binds the signature's variables.
pub fn sig_type_chirho(type_chirho: LTypeChirho) -> LSigTypeChirho {
    let at_chirho = type_chirho.span_chirho;
    let signature_chirho = match type_chirho.node_chirho {
        HsTypeChirho::HsForAllTyChirho {
            telescope_chirho: HsForAllTelescopeChirho::HsForAllInvisChirho(binders_chirho),
            body_chirho,
        } => HsSigTypeChirho {
            binders_chirho: HsOuterTyVarBndrsChirho::HsOuterExplicitChirho(binders_chirho),
            body_chirho,
        },
        other_chirho => HsSigTypeChirho {
            binders_chirho: HsOuterTyVarBndrsChirho::HsOuterImplicitChirho(()),
            body_chirho: LChirho::boxed_chirho(at_chirho, other_chirho),
        },
    };
    LChirho::boxed_chirho(at_chirho, signature_chirho)
}

/// `hsTypeToHsSigWcType`.
pub fn sig_wc_type_chirho(type_chirho: LTypeChirho) -> LHsSigWcTypeChirho<PsChirho> {
    HsWildCardBndrsChirho {
        ext_chirho: (),
        body_chirho: sig_type_chirho(type_chirho),
    }
}

/// Whether a multiplicity is written `1`: GHC asks for that very text.
pub fn is_linear_one_chirho(at_chirho: SpanChirho, value_chirho: &BigInt) -> bool {
    at_chirho.len_chirho() == 1 && *value_chirho == BigInt::from(1)
}

/// `mkMultAnn`: `%1` and `%m`.
pub fn mult_ann_chirho(type_chirho: LTypeChirho) -> HsMultAnnChirho<LTypeChirho> {
    match &type_chirho.node_chirho {
        HsTypeChirho::HsTyLitChirho(HsTyLitChirho::HsNumTyChirho(value_chirho))
            if is_linear_one_chirho(type_chirho.span_chirho, value_chirho) =>
        {
            HsMultAnnChirho::HsLinearAnnChirho
        }
        _ => HsMultAnnChirho::HsExplicitMultChirho(type_chirho),
    }
}

/// `mkBangTy`.
pub fn bang_type_chirho(
    strictness_chirho: SrcStrictnessChirho,
    type_chirho: LTypeChirho,
) -> HsTypeChirho<PsChirho> {
    HsTypeChirho::XHsTypeChirho(HsTypePsExtChirho::HsBangTyChirho(
        HsBangChirho {
            unpackedness_chirho: SrcUnpackednessChirho::NoSrcUnpackChirho,
            strictness_chirho,
        },
        type_chirho,
    ))
}

/// `addUnpackednessP`: `{-# UNPACK #-} !t` is one mark on `t`.
pub fn unpacked_type_chirho(
    pragma_chirho: LChirho<SrcUnpackednessChirho>,
    type_chirho: LTypeChirho,
) -> LTypeChirho {
    let at_chirho = cover_chirho(pragma_chirho.span_chirho, type_chirho.span_chirho);
    let (strictness_chirho, type_chirho) = match type_chirho.node_chirho {
        HsTypeChirho::XHsTypeChirho(HsTypePsExtChirho::HsBangTyChirho(
            HsBangChirho {
                unpackedness_chirho: SrcUnpackednessChirho::NoSrcUnpackChirho,
                strictness_chirho,
            },
            inner_chirho,
        )) => (strictness_chirho, inner_chirho),
        other_chirho => (
            SrcStrictnessChirho::NoSrcStrictChirho,
            LChirho::boxed_chirho(type_chirho.span_chirho, other_chirho),
        ),
    };
    LChirho::boxed_chirho(
        at_chirho,
        HsTypeChirho::XHsTypeChirho(HsTypePsExtChirho::HsBangTyChirho(
            HsBangChirho {
                unpackedness_chirho: pragma_chirho.node_chirho,
                strictness_chirho,
            },
            type_chirho,
        )),
    )
}

/// `DisambTD` at `HsType`: the phrase is a type.
pub fn tree_type_chirho(
    p_chirho: &mut PStateChirho<'_>,
    tree_chirho: LTypeTreeChirho,
) -> PResultChirho<LTypeChirho> {
    use HsTypeChirho as T;
    let LChirho {
        span_chirho: at_chirho,
        node_chirho,
    } = *tree_chirho;
    let type_chirho = match node_chirho {
        TypeTreeChirho::HeadChirho(type_chirho) => type_chirho,
        TypeTreeChirho::OperatorChirho(name_chirho) => {
            return fail_op_few_args_chirho(p_chirho, name_chirho);
        }
        TypeTreeChirho::AppChirho(function_chirho, argument_chirho) => T::HsAppTyChirho(
            tree_type_chirho(p_chirho, function_chirho)?,
            argument_chirho,
        ),
        TypeTreeChirho::AppKindChirho(function_chirho, _, kind_chirho) => {
            T::HsAppKindTyChirho(tree_type_chirho(p_chirho, function_chirho)?, kind_chirho)
        }
        TypeTreeChirho::OpChirho(promotion_chirho, left_chirho, name_chirho, right_chirho) => {
            T::HsOpTyChirho(
                promotion_chirho,
                tree_type_chirho(p_chirho, left_chirho)?,
                name_chirho,
                tree_type_chirho(p_chirho, right_chirho)?,
            )
        }
        TypeTreeChirho::UnpackednessChirho(pragma_chirho, inner_chirho) => {
            let type_chirho = tree_type_chirho(p_chirho, inner_chirho)?;
            return Ok(unpacked_type_chirho(pragma_chirho, type_chirho));
        }
    };
    Ok(LChirho::boxed_chirho(at_chirho, type_chirho))
}

/// `failOpFewArgs`.
pub fn fail_op_few_args_chirho<T>(
    p_chirho: &mut PStateChirho<'_>,
    operator_chirho: LNameChirho,
) -> PResultChirho<T> {
    p_chirho.fatal_about_chirho(
        operator_chirho.span_chirho,
        PsErrorChirho::PsErrOpFewArgsChirho,
        operator_chirho.node_chirho.text_chirho(),
    )
}

/// `DataConBuilder`: a constructor in a declaration of the Haskell 98 form.
pub enum DataConBuilderChirho {
    PrefixChirho(LNameChirho, Vec<LTypeChirho>),
    InfixChirho(LTypeChirho, LNameChirho, LTypeChirho),
}

/// `DisambTD` at `DataConBuilder`: the phrase declares a constructor.
pub fn tree_constructor_chirho(
    p_chirho: &mut PStateChirho<'_>,
    tree_chirho: LTypeTreeChirho,
) -> PResultChirho<DataConBuilderChirho> {
    use DataConBuilderChirho as C;
    use PsErrorChirho as X;
    let LChirho {
        span_chirho: at_chirho,
        node_chirho,
    } = *tree_chirho;
    match node_chirho {
        // `tyToDataConBuilder`.
        TypeTreeChirho::HeadChirho(HsTypeChirho::HsTyVarChirho(promotion_chirho, name_chirho)) => {
            let name_chirho = data_con_name_chirho(p_chirho, name_chirho)?;
            check_not_promoted_chirho(p_chirho, promotion_chirho, name_chirho);
            Ok(C::PrefixChirho(name_chirho, Vec::new()))
        }
        TypeTreeChirho::HeadChirho(HsTypeChirho::HsTupleTyChirho(sort_chirho, types_chirho)) => {
            let boxity_chirho = match sort_chirho {
                HsTupleSortChirho::HsBoxedOrConstraintTupleChirho => BoxityChirho::BoxedChirho,
                HsTupleSortChirho::HsUnboxedTupleChirho => BoxityChirho::UnboxedChirho,
            };
            let thing_chirho =
                WiredThingChirho::TupleDataConChirho(boxity_chirho, types_chirho.len());
            Ok(C::PrefixChirho(
                LChirho::new_chirho(at_chirho, RdrNameChirho::wired_chirho(thing_chirho)),
                types_chirho,
            ))
        }
        TypeTreeChirho::HeadChirho(_) => {
            p_chirho.fatal_chirho(at_chirho, X::PsErrInvalidDataConChirho)
        }
        TypeTreeChirho::OperatorChirho(name_chirho) => {
            fail_op_few_args_chirho(p_chirho, name_chirho)
        }
        TypeTreeChirho::AppChirho(function_chirho, argument_chirho) => {
            match tree_constructor_chirho(p_chirho, function_chirho)? {
                C::PrefixChirho(name_chirho, mut arguments_chirho) => {
                    arguments_chirho.push(argument_chirho);
                    Ok(C::PrefixChirho(name_chirho, arguments_chirho))
                }
                // The grammar applies no operator form.
                C::InfixChirho(..) => {
                    p_chirho.fatal_chirho(at_chirho, X::PsErrInvalidDataConChirho)
                }
            }
        }
        TypeTreeChirho::AppKindChirho(_, at_sign_chirho, _) => {
            p_chirho.fatal_chirho(at_sign_chirho, X::PsErrUnexpectedKindAppInDataConChirho)
        }
        TypeTreeChirho::OpChirho(promotion_chirho, left_chirho, name_chirho, right_chirho) => {
            let left_chirho = tree_type_chirho(p_chirho, left_chirho)?;
            let right_chirho = tree_type_chirho(p_chirho, right_chirho)?;
            let mut inner_chirho = &right_chirho;
            while let HsTypeChirho::XHsTypeChirho(HsTypePsExtChirho::HsBangTyChirho(
                _,
                next_chirho,
            )) = &inner_chirho.node_chirho
            {
                inner_chirho = next_chirho;
            }
            if matches!(inner_chirho.node_chirho, HsTypeChirho::HsOpTyChirho(..)) {
                p_chirho.error_chirho(at_chirho, X::PsErrInvalidInfixDataConChirho);
            }
            let name_chirho = data_con_name_chirho(p_chirho, name_chirho)?;
            check_not_promoted_chirho(p_chirho, promotion_chirho, name_chirho);
            Ok(C::InfixChirho(left_chirho, name_chirho, right_chirho))
        }
        TypeTreeChirho::UnpackednessChirho(pragma_chirho, inner_chirho) => {
            match tree_constructor_chirho(p_chirho, inner_chirho)? {
                C::InfixChirho(left_chirho, name_chirho, right_chirho) => Ok(C::InfixChirho(
                    unpacked_type_chirho(pragma_chirho, left_chirho),
                    name_chirho,
                    right_chirho,
                )),
                prefix_chirho => {
                    p_chirho.error_chirho(pragma_chirho.span_chirho, X::PsErrUnpackDataConChirho);
                    Ok(prefix_chirho)
                }
            }
        }
    }
}

impl DataConBuilderChirho {
    /// `dataConBuilderCon` and `dataConBuilderDetails`.
    pub fn parts_chirho(self) -> (LNameChirho, HsConDeclH98DetailsChirho<PsChirho>) {
        match self {
            Self::InfixChirho(left_chirho, name_chirho, right_chirho) => (
                name_chirho,
                HsConDetailsChirho::InfixConChirho(
                    plain_field_chirho(left_chirho),
                    plain_field_chirho(right_chirho),
                ),
            ),
            Self::PrefixChirho(name_chirho, mut arguments_chirho) => {
                if arguments_chirho.len() == 1
                    && is_record_type_chirho(&arguments_chirho[0])
                    && let Some(record_chirho) = arguments_chirho.pop()
                    && let HsTypeChirho::XHsTypeChirho(HsTypePsExtChirho::HsRecTyChirho(
                        fields_chirho,
                    )) = record_chirho.node_chirho
                {
                    return (
                        name_chirho,
                        HsConDetailsChirho::RecConChirho(LChirho::new_chirho(
                            record_chirho.span_chirho,
                            fields_chirho,
                        )),
                    );
                }
                (
                    name_chirho,
                    HsConDetailsChirho::PrefixConChirho(
                        arguments_chirho
                            .into_iter()
                            .map(plain_field_chirho)
                            .collect(),
                    ),
                )
            }
        }
    }
}

/// `tyConToDataCon`: the name after `data T =` was read as a type's.
pub fn data_con_name_chirho(
    p_chirho: &mut PStateChirho<'_>,
    name_chirho: LNameChirho,
) -> PResultChirho<LNameChirho> {
    let name_text_chirho = name_chirho.node_chirho.text_chirho();
    let allowed_chirho = !name_chirho.node_chirho.is_type_var_chirho()
        && (!name_chirho.node_chirho.is_symbol_chirho() || name_text_chirho.starts_with(':'));
    if !allowed_chirho {
        return p_chirho.fatal_about_chirho(
            name_chirho.span_chirho,
            PsErrorChirho::PsErrNotADataConChirho,
            name_text_chirho,
        );
    }
    Ok(name_chirho
        .map_chirho(|name_chirho| name_chirho.in_space_chirho(NameSpaceChirho::DataNameChirho)))
}

fn check_not_promoted_chirho(
    p_chirho: &mut PStateChirho<'_>,
    promotion_chirho: PromotionFlagChirho,
    name_chirho: LNameChirho,
) {
    if promotion_chirho == PromotionFlagChirho::IsPromotedChirho {
        p_chirho.error_chirho(
            name_chirho.span_chirho,
            PsErrorChirho::PsErrIllegalPromotionQuoteDataConChirho,
        );
    }
}

/// `mkConDeclField`: the marks of a field stand beside its type.
pub fn con_decl_field_chirho(
    multiplicity_chirho: HsMultAnnChirho<LTypeChirho>,
    type_chirho: LTypeChirho,
) -> HsConDeclFieldChirho<PsChirho> {
    let at_chirho = type_chirho.span_chirho;
    let (bang_chirho, type_chirho) = match type_chirho.node_chirho {
        HsTypeChirho::XHsTypeChirho(HsTypePsExtChirho::HsBangTyChirho(
            bang_chirho,
            inner_chirho,
        )) => (bang_chirho, inner_chirho),
        other_chirho => (
            HsBangChirho {
                unpackedness_chirho: SrcUnpackednessChirho::NoSrcUnpackChirho,
                strictness_chirho: SrcStrictnessChirho::NoSrcStrictChirho,
            },
            LChirho::boxed_chirho(at_chirho, other_chirho),
        ),
    };
    HsConDeclFieldChirho {
        unpackedness_chirho: bang_chirho.unpackedness_chirho,
        strictness_chirho: bang_chirho.strictness_chirho,
        multiplicity_chirho,
        type_chirho,
    }
}

/// `hsPlainTypeField`.
pub fn plain_field_chirho(type_chirho: LTypeChirho) -> HsConDeclFieldChirho<PsChirho> {
    con_decl_field_chirho(HsMultAnnChirho::HsUnannotatedChirho, type_chirho)
}

/// `checkContext`: the constraints before `=>`.
pub fn check_context_chirho(
    p_chirho: &PStateChirho<'_>,
    type_chirho: LTypeChirho,
) -> LContextChirho {
    let at_chirho = type_chirho.span_chirho;
    let mut inner_chirho = &type_chirho;
    let tuple_chirho = loop {
        match &inner_chirho.node_chirho {
            HsTypeChirho::HsParTyChirho(next_chirho) => inner_chirho = next_chirho,
            HsTypeChirho::HsTupleTyChirho(HsTupleSortChirho::HsBoxedOrConstraintTupleChirho, _) => {
                break true;
            }
            HsTypeChirho::HsExplicitTupleTyChirho(..) => break !puns_allowed_chirho(p_chirho),
            _ => break false,
        }
    };
    if !tuple_chirho {
        return LChirho::new_chirho(at_chirho, vec![type_chirho]);
    }
    let mut type_chirho = type_chirho;
    let parts_chirho = loop {
        match type_chirho.node_chirho {
            HsTypeChirho::HsParTyChirho(next_chirho) => type_chirho = next_chirho,
            HsTypeChirho::HsTupleTyChirho(_, parts_chirho)
            | HsTypeChirho::HsExplicitTupleTyChirho(_, parts_chirho) => break parts_chirho,
            _ => break Vec::new(),
        }
    };
    LChirho::new_chirho(at_chirho, parts_chirho)
}

/// The head of a declaration: the name it defines and what the name is applied to.
pub struct HeaderChirho {
    pub name_chirho: LNameChirho,
    pub arguments_chirho: Vec<LHsTypeArgChirho<PsChirho>>,
    pub fixity_chirho: LexicalFixityChirho,
}

/// `checkTyClHdr`.
pub fn check_ty_cl_hdr_chirho(
    p_chirho: &mut PStateChirho<'_>,
    is_class_chirho: bool,
    type_chirho: LTypeChirho,
) -> PResultChirho<HeaderChirho> {
    use HsTypeChirho as T;
    let mut type_chirho = type_chirho;
    // The last argument first.
    let mut arguments_chirho: Vec<LHsTypeArgChirho<PsChirho>> = Vec::new();
    let mut fixity_chirho = LexicalFixityChirho::PrefixChirho;
    let name_chirho = loop {
        let at_chirho = type_chirho.span_chirho;
        match type_chirho.node_chirho {
            T::HsParTyChirho(inner_chirho) => {
                if matches!(inner_chirho.node_chirho, T::HsStarTyChirho) {
                    let name_chirho =
                        RdrNameChirho::unqual_chirho(NameSpaceChirho::TcClsNameChirho, "*");
                    break LChirho::new_chirho(at_chirho, name_chirho);
                }
                type_chirho = inner_chirho;
            }
            T::HsTyVarChirho(_, name_chirho) if name_chirho.node_chirho.is_type_con_chirho() => {
                break name_chirho;
            }
            T::HsOpTyChirho(_, left_chirho, name_chirho, right_chirho)
                if name_chirho.node_chirho.is_type_con_chirho() =>
            {
                fixity_chirho = LexicalFixityChirho::InfixChirho;
                arguments_chirho.push(HsArgChirho::HsValArgChirho(right_chirho));
                arguments_chirho.push(HsArgChirho::HsValArgChirho(left_chirho));
                break name_chirho;
            }
            T::HsAppTyChirho(function_chirho, argument_chirho) => {
                arguments_chirho.push(HsArgChirho::HsValArgChirho(argument_chirho));
                type_chirho = function_chirho;
            }
            T::HsAppKindTyChirho(function_chirho, kind_chirho) => {
                arguments_chirho.push(HsArgChirho::HsTypeArgChirho(kind_chirho));
                type_chirho = function_chirho;
            }
            T::HsTupleTyChirho(HsTupleSortChirho::HsBoxedOrConstraintTupleChirho, parts_chirho)
                if arguments_chirho.is_empty() =>
            {
                let arity_chirho = parts_chirho.len();
                arguments_chirho.extend(
                    parts_chirho
                        .into_iter()
                        .rev()
                        .map(HsArgChirho::HsValArgChirho),
                );
                let name_chirho = if is_class_chirho {
                    constraint_tuple_name_chirho(arity_chirho)
                } else {
                    RdrNameChirho::wired_chirho(WiredThingChirho::TupleTyConChirho(
                        BoxityChirho::BoxedChirho,
                        arity_chirho,
                    ))
                };
                break LChirho::new_chirho(at_chirho, name_chirho);
            }
            _ => {
                return p_chirho
                    .fatal_chirho(at_chirho, PsErrorChirho::PsErrMalformedTyOrClDeclChirho);
            }
        }
    };
    arguments_chirho.reverse();
    Ok(HeaderChirho {
        name_chirho,
        arguments_chirho,
        fixity_chirho,
    })
}

/// `cTupleTyConName`.
fn constraint_tuple_name_chirho(arity_chirho: usize) -> RdrNameChirho {
    let text_chirho = match arity_chirho {
        0 => "CUnit".to_owned(),
        1 => "CSolo".to_owned(),
        _ => format!("CTuple{arity_chirho}"),
    };
    RdrNameChirho::OrigChirho(
        ModuleChirho::new_chirho(INTERNAL_UNIT_CHIRHO, "GHC.Internal.Classes"),
        OccNameChirho::tc_chirho(text_chirho.as_str()),
    )
}

/// `checkTyVars`: what a declared type or class is applied to must be variables.
pub fn check_ty_vars_chirho(
    p_chirho: &mut PStateChirho<'_>,
    header_chirho: LNameChirho,
    arguments_chirho: Vec<LHsTypeArgChirho<PsChirho>>,
) -> PResultChirho<LHsQTyVarsChirho<PsChirho>> {
    let mut explicit_chirho = Vec::with_capacity(arguments_chirho.len());
    for argument_chirho in arguments_chirho {
        let (flag_chirho, type_chirho) = match argument_chirho {
            HsArgChirho::HsValArgChirho(type_chirho) => {
                (HsBndrVisChirho::HsBndrRequiredChirho, type_chirho)
            }
            HsArgChirho::HsTypeArgChirho(type_chirho) => {
                (HsBndrVisChirho::HsBndrInvisibleChirho, type_chirho)
            }
            HsArgChirho::HsArgParChirho => {
                return p_chirho.fatal_chirho(
                    header_chirho.span_chirho,
                    PsErrorChirho::PsErrMalformedDeclChirho,
                );
            }
        };
        explicit_chirho.push(header_binder_chirho(p_chirho, flag_chirho, type_chirho)?);
    }
    Ok(LHsQTyVarsChirho {
        ext_chirho: (),
        explicit_chirho,
    })
}

fn header_binder_chirho(
    p_chirho: &mut PStateChirho<'_>,
    flag_chirho: HsBndrVisChirho,
    type_chirho: LTypeChirho,
) -> PResultChirho<LBinderChirho<HsBndrVisChirho>> {
    let at_chirho = match flag_chirho {
        HsBndrVisChirho::HsBndrRequiredChirho => type_chirho.span_chirho,
        HsBndrVisChirho::HsBndrInvisibleChirho => with_sign_chirho(type_chirho.span_chirho),
    };
    let mut type_chirho = type_chirho;
    let mut within_chirho = type_chirho.span_chirho;
    let mut kind_chirho = None;
    let var_chirho = loop {
        match type_chirho.node_chirho {
            HsTypeChirho::HsParTyChirho(inner_chirho) if kind_chirho.is_none() => {
                within_chirho = inner_chirho.span_chirho;
                type_chirho = inner_chirho;
            }
            HsTypeChirho::HsKindSigChirho(inner_chirho, written_chirho)
                if kind_chirho.is_none() =>
            {
                kind_chirho = Some(written_chirho);
                type_chirho = inner_chirho;
            }
            HsTypeChirho::HsTyVarChirho(_, name_chirho)
                if name_chirho.node_chirho.is_type_var_chirho() =>
            {
                break HsBndrVarChirho::HsBndrVarChirho(name_chirho);
            }
            HsTypeChirho::HsWildCardTyChirho => break HsBndrVarChirho::HsBndrWildCardChirho,
            _ => {
                return p_chirho.fatal_chirho(
                    within_chirho,
                    PsErrorChirho::PsErrUnexpectedTypeInDeclChirho,
                );
            }
        }
    };
    Ok(LChirho::new_chirho(
        at_chirho,
        HsTyVarBndrChirho {
            flag_chirho,
            var_chirho,
            kind_chirho,
        },
    ))
}

/// The place of `@t` or `%m`, given that of what comes after the sign: the lexer takes the
/// signs for these only where nothing stands between the two.
pub fn with_sign_chirho(after_chirho: SpanChirho) -> SpanChirho {
    SpanChirho::new_chirho(
        after_chirho.file_id_chirho(),
        ByteOffsetChirho::new_chirho(after_chirho.start_chirho().as_u32_chirho() - 1),
        after_chirho.end_chirho(),
    )
}

/// `fromSpecTyVarBndrs`: binders of a place where `{a}` means nothing.
pub fn plain_binders_chirho(
    p_chirho: &mut PStateChirho<'_>,
    binders_chirho: Vec<LBinderChirho<SpecificityChirho>>,
) -> PResultChirho<Vec<LBinderChirho<()>>> {
    binders_chirho
        .into_iter()
        .map(|binder_chirho| plain_binder_chirho(p_chirho, binder_chirho))
        .collect()
}

/// `fromSpecTyVarBndr`.
pub fn plain_binder_chirho(
    p_chirho: &mut PStateChirho<'_>,
    binder_chirho: LBinderChirho<SpecificityChirho>,
) -> PResultChirho<LBinderChirho<()>> {
    if binder_chirho.node_chirho.flag_chirho == SpecificityChirho::InferredChirho {
        return p_chirho.fatal_chirho(
            binder_chirho.span_chirho,
            PsErrorChirho::PsErrInferredTypeVarNotAllowedChirho,
        );
    }
    Ok(binder_chirho.map_chirho(|binder_chirho| HsTyVarBndrChirho {
        flag_chirho: (),
        var_chirho: binder_chirho.var_chirho,
        kind_chirho: binder_chirho.kind_chirho,
    }))
}

/// `setTelescopeBndrsNameSpace`: the `forall` of an expression binds term variables.
pub fn telescope_in_space_chirho(
    telescope_chirho: TelescopeChirho,
    space_chirho: NameSpaceChirho,
) -> TelescopeChirho {
    match telescope_chirho {
        HsForAllTelescopeChirho::HsForAllVisChirho(binders_chirho) => {
            HsForAllTelescopeChirho::HsForAllVisChirho(binders_in_space_chirho(
                binders_chirho,
                space_chirho,
            ))
        }
        HsForAllTelescopeChirho::HsForAllInvisChirho(binders_chirho) => {
            HsForAllTelescopeChirho::HsForAllInvisChirho(binders_in_space_chirho(
                binders_chirho,
                space_chirho,
            ))
        }
    }
}

fn binders_in_space_chirho<Flag>(
    mut binders_chirho: Vec<LBinderChirho<Flag>>,
    space_chirho: NameSpaceChirho,
) -> Vec<LBinderChirho<Flag>> {
    for binder_chirho in &mut binders_chirho {
        if let HsBndrVarChirho::HsBndrVarChirho(name_chirho) =
            &mut binder_chirho.node_chirho.var_chirho
        {
            name_chirho.node_chirho = name_chirho.node_chirho.in_space_chirho(space_chirho);
        }
    }
    binders_chirho
}

/// `punsAllowed`: `(a, b)` and `[a]` are the types of tuples and lists, and not the
/// promoted values.
pub fn puns_allowed_chirho(p_chirho: &PStateChirho<'_>) -> bool {
    p_chirho.on_chirho(ExtensionChirho::ListTuplePunsChirho)
}

/// `requireLTPuns`: a notation that exists only with the punning ones.
pub fn require_lt_puns_chirho(p_chirho: &mut PStateChirho<'_>, at_chirho: SpanChirho) {
    if !puns_allowed_chirho(p_chirho) {
        p_chirho.error_chirho(at_chirho, PsErrorChirho::PsErrInvalidPunChirho);
    }
}

/// `mkTupleSyntaxTy`.
pub fn tuple_syntax_type_chirho(
    p_chirho: &PStateChirho<'_>,
    parts_chirho: Vec<LTypeChirho>,
) -> HsTypeChirho<PsChirho> {
    if puns_allowed_chirho(p_chirho) {
        HsTypeChirho::HsTupleTyChirho(
            HsTupleSortChirho::HsBoxedOrConstraintTupleChirho,
            parts_chirho,
        )
    } else {
        HsTypeChirho::HsExplicitTupleTyChirho(PromotionFlagChirho::NotPromotedChirho, parts_chirho)
    }
}

/// `mkTupleSyntaxTycon`.
pub fn tuple_syntax_name_chirho(
    p_chirho: &PStateChirho<'_>,
    boxity_chirho: BoxityChirho,
    arity_chirho: usize,
) -> RdrNameChirho {
    RdrNameChirho::wired_chirho(if puns_allowed_chirho(p_chirho) {
        WiredThingChirho::TupleTyConChirho(boxity_chirho, arity_chirho)
    } else {
        WiredThingChirho::TupleDataConChirho(boxity_chirho, arity_chirho)
    })
}

/// `mkListSyntaxTy0` and `mkListSyntaxTy1`: `[]` and `[a]`.
pub fn list_syntax_type_chirho(
    p_chirho: &PStateChirho<'_>,
    at_chirho: SpanChirho,
    element_chirho: Option<LTypeChirho>,
) -> HsTypeChirho<PsChirho> {
    if !puns_allowed_chirho(p_chirho) {
        return HsTypeChirho::HsExplicitListTyChirho(
            PromotionFlagChirho::NotPromotedChirho,
            element_chirho.into_iter().collect(),
        );
    }
    match element_chirho {
        Some(element_chirho) => HsTypeChirho::HsListTyChirho(element_chirho),
        None => HsTypeChirho::HsTyVarChirho(
            PromotionFlagChirho::NotPromotedChirho,
            LChirho::new_chirho(
                at_chirho,
                RdrNameChirho::wired_chirho(WiredThingChirho::ListTyConChirho),
            ),
        ),
    }
}

/// `splitLHsGadtTy`: the type of a constructor in the GADT form, taken apart.
pub struct GadtTypeChirho {
    pub outer_binders_chirho: LChirho<HsOuterSigTyVarBndrsChirho<PsChirho>>,
    pub inner_binders_chirho: Vec<TelescopeChirho>,
    pub context_chirho: Option<LContextChirho>,
    pub body_chirho: LTypeChirho,
}

pub fn split_gadt_type_chirho(signature_chirho: LSigTypeChirho) -> GadtTypeChirho {
    let LChirho {
        span_chirho,
        node_chirho:
            HsSigTypeChirho {
                binders_chirho,
                body_chirho,
            },
    } = *signature_chirho;
    let binders_at_chirho = match &binders_chirho {
        HsOuterTyVarBndrsChirho::HsOuterImplicitChirho(()) => span_chirho,
        HsOuterTyVarBndrsChirho::HsOuterExplicitChirho(binders_chirho) => binders_chirho
            .iter()
            .fold(SpanChirho::DUMMY_CHIRHO, |span_chirho, binder_chirho| {
                cover_chirho(span_chirho, binder_chirho.span_chirho)
            }),
    };
    let mut whole_chirho = GadtTypeChirho {
        outer_binders_chirho: LChirho::new_chirho(binders_at_chirho, binders_chirho),
        inner_binders_chirho: Vec::new(),
        context_chirho: None,
        body_chirho,
    };
    if is_nested_record_chirho(&whole_chirho.body_chirho) {
        // A record takes no `forall` of its own: the type stays whole, for the message.
        return whole_chirho;
    }
    loop {
        let LChirho {
            span_chirho,
            node_chirho,
        } = *whole_chirho.body_chirho;
        match node_chirho {
            HsTypeChirho::HsForAllTyChirho {
                telescope_chirho,
                body_chirho,
            } if whole_chirho.context_chirho.is_none() => {
                whole_chirho.inner_binders_chirho.push(telescope_chirho);
                whole_chirho.body_chirho = body_chirho;
            }
            HsTypeChirho::HsQualTyChirho {
                context_chirho,
                body_chirho,
            } if whole_chirho.context_chirho.is_none() => {
                whole_chirho.context_chirho = Some(context_chirho);
                whole_chirho.body_chirho = body_chirho;
            }
            other_chirho => {
                whole_chirho.body_chirho = LChirho::boxed_chirho(span_chirho, other_chirho);
                return whole_chirho;
            }
        }
    }
}

/// Whether the type is a `forall` over a constructor that takes a record.
fn is_nested_record_chirho(type_chirho: &LTypeChirho) -> bool {
    let mut inner_chirho = type_chirho;
    let mut foralls_chirho = false;
    while let HsTypeChirho::HsForAllTyChirho { body_chirho, .. } = &inner_chirho.node_chirho {
        foralls_chirho = true;
        inner_chirho = body_chirho;
    }
    if let HsTypeChirho::HsQualTyChirho { body_chirho, .. } = &inner_chirho.node_chirho {
        inner_chirho = body_chirho;
    }
    foralls_chirho
        && matches!(&inner_chirho.node_chirho, HsTypeChirho::HsFunTyChirho(_, argument_chirho, _)
            if is_record_type_chirho(argument_chirho))
}

pub fn is_record_type_chirho(type_chirho: &LTypeChirho) -> bool {
    matches!(
        type_chirho.node_chirho,
        HsTypeChirho::XHsTypeChirho(HsTypePsExtChirho::HsRecTyChirho(_))
    )
}

/// `splitHsFunType`: the arguments and the result, through parentheses.
pub fn split_function_type_chirho(
    type_chirho: LTypeChirho,
) -> (Vec<HsConDeclFieldChirho<PsChirho>>, LTypeChirho) {
    let mut arguments_chirho = Vec::new();
    let mut type_chirho = type_chirho;
    loop {
        let LChirho {
            span_chirho,
            node_chirho,
        } = *type_chirho;
        match node_chirho {
            HsTypeChirho::HsParTyChirho(inner_chirho) => type_chirho = inner_chirho,
            HsTypeChirho::HsFunTyChirho(multiplicity_chirho, argument_chirho, result_chirho) => {
                arguments_chirho.push(con_decl_field_chirho(multiplicity_chirho, argument_chirho));
                type_chirho = result_chirho;
            }
            other_chirho => {
                return (
                    arguments_chirho,
                    LChirho::boxed_chirho(span_chirho, other_chirho),
                );
            }
        }
    }
}
