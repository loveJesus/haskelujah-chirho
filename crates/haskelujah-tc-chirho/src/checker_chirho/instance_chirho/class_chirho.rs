// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! What a class constraint can be solved with at the top level: an instance, or for some
//! classes the compiler itself. `compiler/GHC/Tc/Instance/Class.hs`.
//! workflow: next-pipeline-chirho/front-end-chirho/constraint-solver-chirho

use std::rc::Rc;

use haskelujah_syntax_chirho::hs_chirho::{
    INTERNAL_UNIT_CHIRHO, ModuleChirho, NameSpaceChirho, OccNameChirho, WarningTxtChirho,
    external_name_chirho,
};

use crate::checker_chirho::constraint_chirho::{
    CoercionChirho, CtLocChirho, CtOriginChirho, EvExprChirho, EvLitChirho, EvTermChirho,
    EvTypeableChirho,
};
use crate::checker_chirho::environment_chirho::{
    PotentialUnifiersChirho, lookup_id_chirho, lookup_inst_env_chirho,
};
use crate::checker_chirho::monad_chirho::{TcMChirho, TcRnMessageChirho};
use crate::checker_chirho::things_chirho::{
    AlgTyConFlavChirho, ClassChirho, EqRelChirho, FamTyConFlavChirho, IdChirho, TyConChirho,
    TyConDetailsChirho, TyConKeyChirho, class_method_ty_chirho, is_c_tuple_class_chirho,
    many_ty_chirho, mk_class_pred_chirho, mk_nom_eq_pred_chirho, ty_con_chirho, ty_con_ty_chirho,
};
use crate::checker_chirho::types_chirho::{
    KindChirho, PredTypeChirho, TyVarChirho, TypeChirho, TypeNodeChirho, core_view_chirho,
    drop_for_alls_chirho, eq_type_chirho, is_char_lit_ty_chirho, is_concrete_type_chirho,
    is_for_all_ty_chirho, is_lifted_type_kind_chirho, is_num_lit_ty_chirho, is_str_lit_ty_chirho,
    is_tau_ty_chirho, mk_invis_fun_ty_chirho, mk_ty_con_app_chirho, mk_ty_var_ty_chirho,
    mk_ty_var_tys_chirho, mk_type_app_chirho, mk_vis_fun_ty_many_chirho, split_app_ty_maybe_chirho,
    split_fun_ty_maybe_chirho, split_ty_con_app_maybe_chirho,
    tc_split_for_all_invis_ty_vars_chirho, tc_split_phi_ty_chirho,
    tc_split_ty_con_app_maybe_chirho, ty_co_vars_of_type_chirho, ty_con_app_ty_con_maybe_chirho,
    type_kind_chirho,
};

/// `ClsInstResult`.
pub enum ClsInstResultChirho {
    /// Definitely no instance.
    NoInstanceChirho,
    OneInstChirho(OneInstChirho),
    /// More than one may match, or one may match once more is known.
    NotSureChirho,
}

/// `OneInst`: the instance to use, and what it needs in its turn.
pub struct OneInstChirho {
    pub cir_new_theta_chirho: Vec<PredTypeChirho>,
    pub cir_mk_ev_chirho: MkEvidenceChirho,
    /// Whether any other solution would be as good (`EvCanonical`).
    pub cir_canonical_chirho: bool,
    pub cir_what_chirho: InstanceWhatChirho,
}

/// How the evidence is made of the evidence of `cir_new_theta`.
pub type MkEvidenceChirho = Box<dyn FnOnce(Vec<EvExprChirho>) -> EvTermChirho>;

/// `InstanceWhat`.
#[derive(Clone, Copy, Debug)]
pub enum InstanceWhatChirho {
    /// `~`, `~~` or `Coercible`.
    BuiltinEqInstanceChirho,
    BuiltinTypeableInstanceChirho(TyConChirho),
    BuiltinInstanceChirho,
    /// A quantified constraint.
    LocalInstanceChirho,
    TopLevInstanceChirho {
        iw_dfun_id_chirho: IdChirho,
        /// It overlaps nothing that Safe Haskell objects to.
        iw_safe_over_chirho: bool,
        iw_warn_chirho: Option<&'static WarningTxtChirho>,
    },
}

impl InstanceWhatChirho {
    /// `safeOverlap`.
    pub fn safe_overlap_chirho(self) -> bool {
        !matches!(
            self,
            Self::TopLevInstanceChirho {
                iw_safe_over_chirho: false,
                ..
            }
        )
    }

    /// `instanceReturnsDictCon`: the evidence is a dictionary at once, so that a loop
    /// through it is productive.
    pub fn returns_dict_con_chirho(self) -> bool {
        !matches!(
            self,
            Self::BuiltinEqInstanceChirho | Self::LocalInstanceChirho
        )
    }
}

/// An instance the compiler makes, whose evidence is the only one there is.
fn built_in_chirho(
    cir_new_theta_chirho: Vec<PredTypeChirho>,
    cir_mk_ev_chirho: MkEvidenceChirho,
) -> ClsInstResultChirho {
    ClsInstResultChirho::OneInstChirho(OneInstChirho {
        cir_new_theta_chirho,
        cir_mk_ev_chirho,
        cir_canonical_chirho: true,
        cir_what_chirho: InstanceWhatChirho::BuiltinInstanceChirho,
    })
}

impl TcMChirho<'_> {
    /// `matchGlobalInst`. With `skip_overlappable`, an instance that others may overlap
    /// does not count (`-fsolve-constant-dicts`).
    pub fn match_global_inst_chirho(
        self,
        skip_overlappable_chirho: bool,
        class_chirho: ClassChirho,
        args_chirho: &'static [TypeChirho],
        loc_chirho: Option<&CtLocChirho>,
    ) -> ClsInstResultChirho {
        if is_c_tuple_class_chirho(class_chirho) {
            return built_in_chirho(
                args_chirho.to_vec(),
                Box::new(move |parts_chirho| {
                    EvExprChirho::dict_app_chirho(class_chirho, args_chirho, parts_chirho).into()
                }),
            );
        }
        let special_chirho = match (class_chirho.class_ty_con_chirho().key_chirho(), args_chirho) {
            (Some(TyConKeyChirho::KnownNatKeyChirho), &[ty_chirho]) => {
                is_num_lit_ty_chirho(ty_chirho).map(|number_chirho| {
                    literal_dict_chirho(
                        class_chirho,
                        ty_chirho,
                        EvLitChirho::NaturalLitChirho(Rc::new(number_chirho.clone())),
                    )
                })
            }
            (Some(TyConKeyChirho::KnownSymbolKeyChirho), &[ty_chirho]) => {
                is_str_lit_ty_chirho(ty_chirho).map(|text_chirho| {
                    literal_dict_chirho(
                        class_chirho,
                        ty_chirho,
                        EvLitChirho::StringLitChirho(Rc::from(text_chirho)),
                    )
                })
            }
            (Some(TyConKeyChirho::KnownCharKeyChirho), &[ty_chirho]) => {
                is_char_lit_ty_chirho(ty_chirho).map(|code_chirho| {
                    literal_dict_chirho(
                        class_chirho,
                        ty_chirho,
                        EvLitChirho::CharLitChirho(code_chirho),
                    )
                })
            }
            (Some(TyConKeyChirho::TypeableKeyChirho), &[kind_chirho, ty_chirho]) => {
                Some(match_typeable_chirho(class_chirho, kind_chirho, ty_chirho))
            }
            (Some(TyConKeyChirho::WithDictKeyChirho), &[class_ty_chirho, meth_ty_chirho]) => {
                Some(self.match_with_dict_chirho(
                    class_chirho,
                    args_chirho,
                    class_ty_chirho,
                    meth_ty_chirho,
                ))
            }
            (Some(TyConKeyChirho::DataToTagKeyChirho), &[levity_chirho, ty_chirho]) => Some(
                self.match_data_to_tag_chirho(class_chirho, args_chirho, levity_chirho, ty_chirho),
            ),
            (Some(TyConKeyChirho::HasFieldKeyChirho), _) => {
                self.match_has_field_chirho(class_chirho, args_chirho, loc_chirho)
            }
            (Some(TyConKeyChirho::UnsatisfiableKeyChirho), _) => {
                Some(ClsInstResultChirho::NoInstanceChirho)
            }
            _ => None,
        };
        special_chirho.unwrap_or_else(|| {
            self.match_inst_env_chirho(skip_overlappable_chirho, class_chirho, args_chirho)
        })
    }

    /// `matchInstEnv`.
    fn match_inst_env_chirho(
        self,
        skip_overlappable_chirho: bool,
        class_chirho: ClassChirho,
        args_chirho: &[TypeChirho],
    ) -> ClsInstResultChirho {
        let found_chirho = lookup_inst_env_chirho(
            true,
            self.gbl_chirho.inst_envs_chirho(),
            class_chirho,
            args_chirho,
        );
        let PotentialUnifiersChirho::NoUnifiersChirho { canonical_chirho } =
            found_chirho.unifiers_chirho
        else {
            return ClsInstResultChirho::NotSureChirho;
        };
        let safe_over_chirho = found_chirho.unsafe_overlapped_chirho.is_empty();
        match found_chirho.matches_chirho.as_slice() {
            [] => ClsInstResultChirho::NoInstanceChirho,
            [(instance_chirho, types_chirho)]
                if safe_over_chirho || !self.top_chirho.safe_haskell_chirho =>
            {
                if skip_overlappable_chirho && instance_chirho.is_overlappable_chirho() {
                    return ClsInstResultChirho::NotSureChirho;
                }
                let dfun_chirho = instance_chirho.dfun_chirho();
                let (types_chirho, cir_new_theta_chirho) =
                    self.inst_dfun_type_chirho(dfun_chirho, types_chirho);
                ClsInstResultChirho::OneInstChirho(OneInstChirho {
                    cir_new_theta_chirho,
                    cir_mk_ev_chirho: Box::new(move |parts_chirho| {
                        EvExprChirho::id_app_chirho(dfun_chirho, &types_chirho, parts_chirho).into()
                    }),
                    cir_canonical_chirho: canonical_chirho,
                    cir_what_chirho: InstanceWhatChirho::TopLevInstanceChirho {
                        iw_dfun_id_chirho: dfun_chirho,
                        iw_safe_over_chirho: safe_over_chirho,
                        iw_warn_chirho: instance_chirho.warning_chirho(),
                    },
                })
            }
            _ => ClsInstResultChirho::NotSureChirho,
        }
    }

    /// `matchWithDict`: `withDict` is the identity, as a class with one method is a newtype
    /// of it.
    fn match_with_dict_chirho(
        self,
        class_chirho: ClassChirho,
        args_chirho: &'static [TypeChirho],
        class_ty_chirho: TypeChirho,
        meth_ty_chirho: TypeChirho,
    ) -> ClsInstResultChirho {
        let Some((con_chirho, con_args_chirho)) = tc_split_ty_con_app_maybe_chirho(class_ty_chirho)
        else {
            return ClsInstResultChirho::NoInstanceChirho;
        };
        let Some(inner_chirho) = con_chirho
            .ty_con_class_maybe_chirho()
            .filter(|_| con_chirho.is_unary_class_ty_con_chirho())
        else {
            return ClsInstResultChirho::NoInstanceChirho;
        };
        let method_ty_chirho = match inner_chirho
            .class_data_con_chirho()
            .inst_arg_tys_chirho(con_args_chirho)
            .as_slice()
        {
            [method_chirho] => method_chirho.scaled_thing_chirho,
            _ => return ClsInstResultChirho::NoInstanceChirho,
        };
        let rep_chirho = TyVarChirho::new_chirho(
            self.new_sys_name_chirho(OccNameChirho::new_chirho(
                NameSpaceChirho::TvNameChirho,
                "r",
            )),
            ty_con_ty_chirho(TyConKeyChirho::RuntimeRepKeyChirho),
        );
        let result_chirho = TyVarChirho::new_chirho(
            self.new_sys_name_chirho(OccNameChirho::new_chirho(
                NameSpaceChirho::TvNameChirho,
                "a",
            )),
            mk_type_app_chirho(mk_ty_var_ty_chirho(rep_chirho)),
        );
        let method_chirho = IdChirho::new_local_chirho(
            self.new_sys_name_chirho(OccNameChirho::var_chirho("withDict_s")),
            many_ty_chirho(),
            meth_ty_chirho,
        );
        let scope_chirho = IdChirho::new_local_chirho(
            self.new_sys_name_chirho(OccNameChirho::var_chirho("withDict_k")),
            many_ty_chirho(),
            mk_invis_fun_ty_chirho(class_ty_chirho, mk_ty_var_ty_chirho(result_chirho)),
        );
        ClsInstResultChirho::OneInstChirho(OneInstChirho {
            cir_new_theta_chirho: vec![mk_nom_eq_pred_chirho(meth_ty_chirho, method_ty_chirho)],
            cir_mk_ev_chirho: Box::new(move |parts_chirho| {
                let co_chirho = parts_chirho
                    .first()
                    .and_then(EvExprChirho::coercion_maybe_chirho)
                    .unwrap_or_else(CoercionChirho::axiom_chirho);
                let dict_chirho = EvExprChirho::dict_app_chirho(
                    inner_chirho,
                    con_args_chirho,
                    [EvExprChirho::VarChirho(method_chirho).cast_chirho(&co_chirho)],
                );
                let body_chirho = EvExprChirho::AppChirho(
                    Rc::new(EvExprChirho::VarChirho(scope_chirho)),
                    Rc::new(dict_chirho),
                );
                let body_chirho = EvExprChirho::LamChirho(
                    method_chirho,
                    Rc::new(EvExprChirho::LamChirho(scope_chirho, Rc::new(body_chirho))),
                );
                let body_chirho = EvExprChirho::TyLamChirho(
                    rep_chirho,
                    Rc::new(EvExprChirho::TyLamChirho(
                        result_chirho,
                        Rc::new(body_chirho),
                    )),
                );
                EvExprChirho::dict_app_chirho(class_chirho, args_chirho, [body_chirho]).into()
            }),
            // Another dictionary would do as well, and mean something else.
            cir_canonical_chirho: false,
            cir_what_chirho: InstanceWhatChirho::BuiltinInstanceChirho,
        })
    }

    /// `matchDataToTag`, after Note [DataToTag overview].
    fn match_data_to_tag_chirho(
        self,
        class_chirho: ClassChirho,
        args_chirho: &'static [TypeChirho],
        levity_chirho: TypeChirho,
        ty_chirho: TypeChirho,
    ) -> ClsInstResultChirho {
        if !is_concrete_type_chirho(levity_chirho) {
            return ClsInstResultChirho::NoInstanceChirho;
        }
        let Some((con_chirho, con_args_chirho)) = tc_split_ty_con_app_maybe_chirho(ty_chirho)
        else {
            return ClsInstResultChirho::NoInstanceChirho;
        };
        let (rep_con_chirho, rep_args_chirho) =
            self.lookup_data_fam_inst_chirho(con_chirho, con_args_chirho);
        let Some(data_cons_chirho) = rep_con_chirho.ty_con_data_cons_maybe_chirho() else {
            return ClsInstResultChirho::NoInstanceChirho;
        };
        let suits_chirho = !rep_con_chirho.is_type_data_ty_con_chirho()
            && !rep_con_chirho.is_new_ty_con_chirho()
            && data_cons_chirho.iter().all(|data_con_chirho| {
                self.gbl_chirho
                    .tcg_scope_chirho
                    .data_con_in_scope_chirho(*data_con_chirho)
            });
        if !suits_chirho {
            return ClsInstResultChirho::NoInstanceChirho;
        }
        // `isSmallFamily`: the tag bits of a pointer say it all.
        let primitive_chirho = if data_cons_chirho.len() <= 7 {
            "dataToTagSmall#"
        } else {
            "dataToTagLarge#"
        };
        let Some(primitive_chirho) = lookup_id_chirho(external_name_chirho(
            ModuleChirho::new_chirho(INTERNAL_UNIT_CHIRHO, "GHC.Internal.Prim"),
            OccNameChirho::new_chirho(NameSpaceChirho::VarNameChirho, primitive_chirho),
        )) else {
            return ClsInstResultChirho::NoInstanceChirho;
        };
        let method_chirho = EvExprChirho::id_app_chirho(
            primitive_chirho,
            &[
                levity_chirho,
                mk_ty_con_app_chirho(rep_con_chirho, &rep_args_chirho),
            ],
            [],
        );
        let method_chirho = if rep_con_chirho == con_chirho {
            method_chirho
        } else {
            method_chirho.cast_chirho(&CoercionChirho::axiom_chirho())
        };
        built_in_chirho(
            Vec::new(),
            Box::new(move |_| {
                EvExprChirho::dict_app_chirho(class_chirho, args_chirho, [method_chirho]).into()
            }),
        )
    }

    /// `matchHasField`: the field of a record type that is in scope; otherwise nothing, and
    /// an instance is looked for.
    fn match_has_field_chirho(
        self,
        class_chirho: ClassChirho,
        args_chirho: &'static [TypeChirho],
        loc_chirho: Option<&CtLocChirho>,
    ) -> Option<ClsInstResultChirho> {
        // `lookupHasFieldLabel`.
        let &[
            _,
            _,
            _,
            field_ty_chirho,
            record_ty_chirho,
            value_ty_chirho,
            ..,
        ] = args_chirho
        else {
            return None;
        };
        let field_chirho = is_str_lit_ty_chirho(field_ty_chirho)?;
        let (con_chirho, con_args_chirho) = tc_split_ty_con_app_maybe_chirho(record_ty_chirho)?;
        let (rep_con_chirho, _) = self.lookup_data_fam_inst_chirho(con_chirho, con_args_chirho);
        let label_chirho = rep_con_chirho
            .ty_con_data_cons_chirho()
            .iter()
            .flat_map(|data_con_chirho| data_con_chirho.field_labels_chirho())
            .find(|label_chirho| {
                let text_chirho = label_chirho.fl_label_chirho();
                text_chirho
                    .text_chirho()
                    .chars()
                    .map(u32::from)
                    .eq(field_chirho.iter().copied())
            })?;
        if !self
            .gbl_chirho
            .tcg_scope_chirho
            .field_in_scope_chirho(label_chirho)
        {
            return None;
        }
        let selector_chirho = lookup_id_chirho(label_chirho.fl_selector_chirho)?;
        let (vars_chirho, rho_chirho) =
            tc_split_for_all_invis_ty_vars_chirho(selector_chirho.type_chirho());
        let (theta_chirho, sel_ty_chirho) = tc_split_phi_ty_chirho(rho_chirho);
        let (mut subst_chirho, new_vars_chirho) = self.new_meta_ty_vars_chirho(&vars_chirho);
        subst_chirho.extend_in_scope_chirho(&ty_co_vars_of_type_chirho(rho_chirho));
        let sel_ty_chirho = subst_chirho.subst_ty_chirho(sel_ty_chirho);
        if selector_chirho.is_naughty_record_selector_chirho() || !is_tau_ty_chirho(sel_ty_chirho) {
            return None;
        }
        if let Some(loc_chirho) = loc_chirho {
            self.warn_incomplete_rec_sel_chirho(selector_chirho, loc_chirho);
        }
        let types_chirho = mk_ty_var_tys_chirho(&new_vars_chirho);
        let mut wanted_chirho = vec![mk_nom_eq_pred_chirho(
            sel_ty_chirho,
            mk_vis_fun_ty_many_chirho(record_ty_chirho, value_ty_chirho),
        )];
        wanted_chirho.extend(subst_chirho.subst_tys_chirho(&theta_chirho));
        Some(built_in_chirho(
            wanted_chirho,
            Box::new(move |parts_chirho| {
                let mut parts_chirho = parts_chirho.into_iter();
                let co_chirho = parts_chirho
                    .next()
                    .as_ref()
                    .and_then(EvExprChirho::coercion_maybe_chirho)
                    .unwrap_or_else(CoercionChirho::axiom_chirho);
                let selection_chirho =
                    EvExprChirho::id_app_chirho(selector_chirho, &types_chirho, parts_chirho)
                        .cast_chirho(&co_chirho);
                EvExprChirho::dict_app_chirho(class_chirho, args_chirho, [selection_chirho]).into()
            }),
        ))
    }

    /// `warnIncompleteRecSel`.
    fn warn_incomplete_rec_sel_chirho(self, selector_chirho: IdChirho, loc_chirho: &CtLocChirho) {
        let partial_chirho = selector_chirho
            .rec_sel_info_chirho()
            .is_some_and(|info_chirho| !info_chirho.rsi_undef_chirho.is_empty());
        if partial_chirho
            && !matches!(
                &*loc_chirho.ctl_origin_chirho,
                CtOriginChirho::GetFieldOriginChirho(_)
            )
        {
            self.set_ct_loc_chirho(loc_chirho, |tc_chirho| {
                tc_chirho.add_warning_chirho(TcRnMessageChirho::HasFieldResolvedIncompleteChirho(
                    selector_chirho.name_chirho(),
                ));
            });
        }
    }
}

/// `makeLitDict`: the dictionary's one method is the literal in the newtype of its type.
fn literal_dict_chirho(
    class_chirho: ClassChirho,
    ty_chirho: TypeChirho,
    literal_chirho: EvLitChirho,
) -> ClsInstResultChirho {
    let method_chirho = class_chirho
        .class_methods_chirho()
        .next()
        .expect("a class of literals has a method");
    let newtype_chirho = ty_con_app_ty_con_maybe_chirho(class_method_ty_chirho(method_chirho))
        .and_then(TyConChirho::ty_con_single_data_con_maybe_chirho)
        .expect("the method of a class of literals is a newtype");
    built_in_chirho(
        Vec::new(),
        Box::new(move |_| {
            let value_chirho = EvExprChirho::id_app_chirho(
                newtype_chirho.wrap_id_chirho(),
                &[ty_chirho],
                [EvExprChirho::LitChirho(literal_chirho)],
            );
            EvExprChirho::dict_app_chirho(class_chirho, &[ty_chirho], [value_chirho]).into()
        }),
    )
}

/// `matchTypeable`, after Note [Typeable (T :: k)] and the ones around it.
fn match_typeable_chirho(
    class_chirho: ClassChirho,
    kind_chirho: KindChirho,
    ty_chirho: TypeChirho,
) -> ClsInstResultChirho {
    if is_for_all_ty_chirho(kind_chirho) {
        return ClsInstResultChirho::NoInstanceChirho;
    }
    let typeable_chirho = move |part_chirho: &TypeChirho| {
        mk_class_pred_chirho(
            class_chirho,
            &[type_kind_chirho(*part_chirho), *part_chirho],
        )
    };
    if let Some((flag_chirho, mult_chirho, argument_chirho, result_chirho)) =
        split_fun_ty_maybe_chirho(ty_chirho)
    {
        if !flag_chirho.is_visible_chirho() {
            return ClsInstResultChirho::NoInstanceChirho;
        }
        return built_in_chirho(
            [mult_chirho, argument_chirho, result_chirho]
                .iter()
                .map(typeable_chirho)
                .collect(),
            Box::new(move |parts_chirho| {
                let [mult_chirho, argument_chirho, result_chirho] = terms_chirho(parts_chirho);
                EvTermChirho::EvTypeableChirho(
                    ty_chirho,
                    Rc::new(EvTypeableChirho::EvTypeableTrFunChirho(
                        mult_chirho,
                        argument_chirho,
                        result_chirho,
                    )),
                )
            }),
        );
    }
    let literal_class_chirho = [
        (
            TyConKeyChirho::NaturalKeyChirho,
            TyConKeyChirho::KnownNatKeyChirho,
        ),
        (
            TyConKeyChirho::SymbolKeyChirho,
            TyConKeyChirho::KnownSymbolKeyChirho,
        ),
        (
            TyConKeyChirho::CharKeyChirho,
            TyConKeyChirho::KnownCharKeyChirho,
        ),
    ]
    .into_iter()
    .find(|(sort_chirho, _)| eq_type_chirho(kind_chirho, ty_con_ty_chirho(*sort_chirho)));
    if let Some((_, known_chirho)) = literal_class_chirho {
        let known_chirho = ty_con_chirho(known_chirho)
            .ty_con_class_maybe_chirho()
            .expect("a class of literals is a class");
        return built_in_chirho(
            vec![mk_class_pred_chirho(known_chirho, &[ty_chirho])],
            Box::new(move |parts_chirho| {
                let [part_chirho] = terms_chirho(parts_chirho);
                EvTermChirho::EvTypeableChirho(
                    ty_chirho,
                    Rc::new(EvTypeableChirho::EvTypeableTyLitChirho(part_chirho)),
                )
            }),
        );
    }
    if let Some((con_chirho, args_chirho)) = split_ty_con_app_maybe_chirho(ty_chirho)
        && only_named_bndrs_applied_chirho(con_chirho, args_chirho.len())
    {
        if !ty_con_is_typeable_chirho(con_chirho) {
            return ClsInstResultChirho::NoInstanceChirho;
        }
        return ClsInstResultChirho::OneInstChirho(OneInstChirho {
            cir_new_theta_chirho: args_chirho.iter().map(typeable_chirho).collect(),
            cir_mk_ev_chirho: Box::new(move |parts_chirho| {
                let parts_chirho = parts_chirho.into_iter().map(EvTermChirho::from).collect();
                EvTermChirho::EvTypeableChirho(
                    ty_chirho,
                    Rc::new(EvTypeableChirho::EvTypeableTyConChirho(
                        con_chirho,
                        parts_chirho,
                    )),
                )
            }),
            cir_canonical_chirho: true,
            cir_what_chirho: InstanceWhatChirho::BuiltinTypeableInstanceChirho(con_chirho),
        });
    }
    match split_app_ty_maybe_chirho(ty_chirho) {
        Some((function_chirho, argument_chirho))
            if !is_for_all_ty_chirho(type_kind_chirho(function_chirho)) =>
        {
            built_in_chirho(
                [function_chirho, argument_chirho]
                    .iter()
                    .map(typeable_chirho)
                    .collect(),
                Box::new(move |parts_chirho| {
                    let [function_chirho, argument_chirho] = terms_chirho(parts_chirho);
                    EvTermChirho::EvTypeableChirho(
                        ty_chirho,
                        Rc::new(EvTypeableChirho::EvTypeableTyAppChirho(
                            function_chirho,
                            argument_chirho,
                        )),
                    )
                }),
            )
        }
        _ => ClsInstResultChirho::NoInstanceChirho,
    }
}

/// The evidence of as many parts as were asked for.
fn terms_chirho<const N: usize>(parts_chirho: Vec<EvExprChirho>) -> [EvTermChirho; N] {
    let parts_chirho: Vec<EvTermChirho> =
        parts_chirho.into_iter().map(EvTermChirho::from).collect();
    let count_chirho = parts_chirho.len();
    parts_chirho
        .try_into()
        .unwrap_or_else(|_| panic!("{N} parts were asked for, {count_chirho} came"))
}

/// `onlyNamedBndrsApplied`: the arguments are the constructor's kind arguments and no more.
fn only_named_bndrs_applied_chirho(con_chirho: TyConChirho, args_chirho: usize) -> bool {
    con_chirho
        .ty_con_binders_chirho()
        .iter()
        .enumerate()
        .all(|(place_chirho, binder_chirho)| {
            (place_chirho < args_chirho) == binder_chirho.flag_chirho.is_named_chirho()
        })
}

/// `tyConIsTypeable`.
pub fn ty_con_is_typeable_chirho(con_chirho: TyConChirho) -> bool {
    // `tyConRepName_maybe`.
    let has_rep_chirho = match con_chirho.details_chirho() {
        TyConDetailsChirho::AlgTyConChirho { flavour_chirho, .. } => matches!(
            **flavour_chirho,
            AlgTyConFlavChirho::VanillaAlgTyConChirho | AlgTyConFlavChirho::ClassTyConChirho(_)
        ),
        TyConDetailsChirho::FamilyTyConChirho { flavour_chirho, .. } => {
            matches!(flavour_chirho, FamTyConFlavChirho::DataFamilyTyConChirho)
        }
        TyConDetailsChirho::PrimTyConChirho => true,
        TyConDetailsChirho::PromotedDataConChirho(data_con_chirho) => !data_con_chirho
            .ty_con_chirho()
            .is_unboxed_sum_ty_con_chirho(),
        TyConDetailsChirho::SynonymTyConChirho { .. }
        | TyConDetailsChirho::TcTyConChirho { .. } => false,
    };
    has_rep_chirho && kind_is_typeable_chirho(drop_for_alls_chirho(con_chirho.ty_con_kind_chirho()))
}

/// `kindIsTypeable`.
fn kind_is_typeable_chirho(kind_chirho: KindChirho) -> bool {
    if let Some(kind_chirho) = core_view_chirho(kind_chirho) {
        return kind_is_typeable_chirho(kind_chirho);
    }
    if is_lifted_type_kind_chirho(kind_chirho) {
        return true;
    }
    match kind_chirho.node_chirho() {
        TypeNodeChirho::TyVarTyChirho(_) | TypeNodeChirho::LitTyChirho(_) => true,
        TypeNodeChirho::AppTyChirho(function_chirho, argument_chirho) => {
            kind_is_typeable_chirho(function_chirho) && kind_is_typeable_chirho(argument_chirho)
        }
        TypeNodeChirho::FunTyChirho {
            ft_mult_chirho: mult_chirho,
            ft_arg_chirho: argument_chirho,
            ft_res_chirho: result_chirho,
            ..
        } => [mult_chirho, argument_chirho, result_chirho]
            .into_iter()
            .all(kind_is_typeable_chirho),
        TypeNodeChirho::TyConAppChirho(con_chirho, args_chirho) => {
            ty_con_is_typeable_chirho(con_chirho)
                && args_chirho
                    .iter()
                    .all(|arg_chirho| kind_is_typeable_chirho(*arg_chirho))
        }
        TypeNodeChirho::ForAllTyChirho(..) => false,
    }
}

/// `matchEqualityInst`: the equality that a class for equalities stands for.
pub fn match_equality_inst_chirho(
    class_chirho: ClassChirho,
    args_chirho: &[TypeChirho],
) -> (EqRelChirho, TypeChirho, TypeChirho) {
    match (class_chirho.class_ty_con_chirho().key_chirho(), args_chirho) {
        (Some(TyConKeyChirho::EqKeyChirho), &[_, left_chirho, right_chirho])
        | (Some(TyConKeyChirho::HeqKeyChirho), &[_, _, left_chirho, right_chirho]) => {
            (EqRelChirho::NomEqChirho, left_chirho, right_chirho)
        }
        (Some(TyConKeyChirho::CoercibleKeyChirho), &[_, left_chirho, right_chirho]) => {
            (EqRelChirho::ReprEqChirho, left_chirho, right_chirho)
        }
        _ => panic!("{class_chirho:?} at {args_chirho:?} is not an equality"),
    }
}
