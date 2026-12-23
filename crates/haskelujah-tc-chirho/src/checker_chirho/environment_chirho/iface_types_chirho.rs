// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! The types and binders of a library's declarations: `tcIfaceType` and the `bindIface…`
//! functions of `compiler/GHC/IfaceToCore.hs`.
//!
//! No interface we ship has a cast or a coercion in a type, which a test makes sure of.
//! workflow: next-pipeline-chirho/front-end-chirho/checker-things-chirho

use haskelujah_bootlib_chirho::interfaces_chirho as iface_chirho;
use haskelujah_syntax_chirho::hs_chirho::{
    BoxityChirho, RoleChirho, SpecificityChirho, WiredThingChirho,
};
use iface_chirho::{
    IfaceAppArgsChirho, IfaceBndrChirho, IfaceForAllBndrChirho, IfaceForAllSpecBndrChirho,
    IfaceTvBndrChirho, IfaceTyConBinderChirho, IfaceTyConChirho, IfaceTyLitChirho, IfaceTypeChirho,
    NameIdChirho, StringIdChirho,
};

use super::global_chirho::{lookup_global_chirho, lookup_ty_con_chirho};
use super::iface_to_core_chirho::{internal_ty_var_name_chirho, tc_roles_chirho};
use super::library_chirho::{library_name_chirho, library_symbol_chirho};
use crate::checker_chirho::lazy_chirho::LazyChirho;
use crate::checker_chirho::things_chirho::builtin_chirho::c_tuple_name_chirho;
use crate::checker_chirho::things_chirho::{
    CoAxiomChirho, TyConBinderChirho, TyConBndrVisChirho, TyConChirho, TyConSignatureChirho,
    TyThingChirho, const_roles_chirho,
};
use crate::checker_chirho::types_chirho::ty_con_app_chirho as ty_con_app_as_written_chirho;
use crate::checker_chirho::types_chirho::{
    ForAllTyBinderChirho, ForAllTyFlagChirho, FunTyFlagChirho, InvisTvBinderChirho, TyVarChirho,
    TypeChirho, VarBndrChirho, mk_app_ty_chirho, mk_char_lit_ty_chirho, mk_for_all_ty_chirho,
    mk_fun_ty_chirho, mk_num_lit_ty_chirho, mk_str_lit_ty_chirho, mk_ty_con_app_chirho,
    mk_ty_var_ty_chirho, type_kind_chirho,
};

/// `IfLclEnv`: the type variables in scope inside a declaration, by their spellings.
#[derive(Clone, Default)]
pub(super) struct IfaceEnvChirho {
    /// The last of a spelling counts.
    vars_chirho: Vec<(StringIdChirho, TyVarChirho)>,
}

impl IfaceEnvChirho {
    fn lookup_chirho(&self, name_chirho: StringIdChirho) -> Option<TyVarChirho> {
        self.vars_chirho
            .iter()
            .rev()
            .find(|(bound_chirho, _)| *bound_chirho == name_chirho)
            .map(|(_, var_chirho)| *var_chirho)
    }

    /// `tcIfaceTyVar`.
    pub(super) fn ty_var_chirho(&self, name_chirho: StringIdChirho) -> TyVarChirho {
        self.lookup_chirho(name_chirho).unwrap_or_else(|| {
            panic!(
                "an interface mentions the unbound variable {}",
                library_symbol_chirho(name_chirho)
            )
        })
    }

    /// The parameters of a type constructor in scope, under the spellings of its interface.
    pub(super) fn with_ty_con_chirho(
        &self,
        names_chirho: &[StringIdChirho],
        con_chirho: TyConChirho,
    ) -> Self {
        let mut env_chirho = self.clone();
        env_chirho.vars_chirho.extend(
            names_chirho
                .iter()
                .copied()
                .zip(con_chirho.ty_con_ty_vars_chirho().iter().copied()),
        );
        env_chirho
    }

    /// `bindIfaceTyVar`.
    fn bind_ty_var_chirho(&mut self, binder_chirho: &IfaceTvBndrChirho) -> TyVarChirho {
        let var_chirho = TyVarChirho::new_chirho(
            internal_ty_var_name_chirho(binder_chirho.name_chirho),
            self.type_chirho(&binder_chirho.kind_chirho),
        );
        self.vars_chirho
            .push((binder_chirho.name_chirho, var_chirho));
        var_chirho
    }

    /// `bindIfaceTyConBinders_AT`: a parameter that is in scope already, as a class's
    /// variables are for its associated families, is the one in scope.
    pub(super) fn bind_ty_con_binders_chirho(
        &mut self,
        binders_chirho: &[IfaceTyConBinderChirho],
    ) -> Vec<TyConBinderChirho> {
        binders_chirho
            .iter()
            .map(|parameter_chirho| {
                let binder_chirho = ty_var_binder_chirho(&parameter_chirho.binder_chirho);
                let var_chirho = self
                    .lookup_chirho(binder_chirho.name_chirho)
                    .unwrap_or_else(|| self.bind_ty_var_chirho(binder_chirho));
                VarBndrChirho::new_chirho(
                    var_chirho,
                    match parameter_chirho.visibility_chirho {
                        iface_chirho::TyConBndrVisChirho::NamedTcbChirho(flag_chirho) => {
                            TyConBndrVisChirho::NamedTcbChirho(tc_flag_chirho(flag_chirho))
                        }
                        iface_chirho::TyConBndrVisChirho::AnonTcbChirho => {
                            TyConBndrVisChirho::AnonTcbChirho
                        }
                    },
                )
            })
            .collect()
    }

    /// The parameters and the kind of a type constructor, when somebody asks for them.
    pub(super) fn signature_chirho(
        &self,
        binders_chirho: Vec<IfaceTyConBinderChirho>,
        res_kind_chirho: IfaceTypeChirho,
        roles_chirho: &[iface_chirho::RoleChirho],
    ) -> LazyChirho<TyConSignatureChirho> {
        let mut env_chirho = self.clone();
        let roles_chirho = tc_roles_chirho(roles_chirho);
        LazyChirho::new_chirho(move || {
            let binders_chirho = env_chirho.bind_ty_con_binders_chirho(&binders_chirho);
            // A family's interface does not say its parameters' roles: they are nominal.
            let roles_chirho = if roles_chirho.is_empty() {
                const_roles_chirho(&binders_chirho, RoleChirho::NominalChirho)
            } else {
                roles_chirho
            };
            let res_kind_chirho = env_chirho.type_chirho(&res_kind_chirho);
            TyConSignatureChirho::new_chirho(binders_chirho, res_kind_chirho, roles_chirho)
        })
    }

    /// `bindIfaceBndrs`.
    pub(super) fn bind_bndrs_chirho(
        &mut self,
        binders_chirho: &[IfaceBndrChirho],
    ) -> Vec<TyVarChirho> {
        binders_chirho
            .iter()
            .map(|binder_chirho| self.bind_ty_var_chirho(ty_var_binder_chirho(binder_chirho)))
            .collect()
    }

    /// `bindIfaceTyVars`, for the variables of an axiom's branch.
    pub(super) fn bind_tv_bndrs_chirho(
        &mut self,
        binders_chirho: &[IfaceTvBndrChirho],
    ) -> Vec<TyVarChirho> {
        binders_chirho
            .iter()
            .map(|binder_chirho| self.bind_ty_var_chirho(binder_chirho))
            .collect()
    }

    /// `bindIfaceForAllBndrs`, for a pattern synonym's variables.
    pub(super) fn bind_spec_bndrs_chirho(
        &mut self,
        binders_chirho: &[IfaceForAllSpecBndrChirho],
    ) -> Vec<InvisTvBinderChirho> {
        binders_chirho
            .iter()
            .map(|spec_chirho| {
                VarBndrChirho::new_chirho(
                    self.bind_ty_var_chirho(ty_var_binder_chirho(&spec_chirho.binder_chirho)),
                    match spec_chirho.specificity_chirho {
                        iface_chirho::SpecificityChirho::InferredSpecChirho => {
                            SpecificityChirho::InferredChirho
                        }
                        iface_chirho::SpecificityChirho::SpecifiedSpecChirho => {
                            SpecificityChirho::SpecifiedChirho
                        }
                    },
                )
            })
            .collect()
    }

    /// The variables of these binders, all of which are in scope.
    pub(super) fn bound_bndrs_chirho(
        &self,
        binders_chirho: &[IfaceForAllBndrChirho],
    ) -> Vec<ForAllTyBinderChirho> {
        binders_chirho
            .iter()
            .map(|user_chirho| {
                let binder_chirho = ty_var_binder_chirho(&user_chirho.binder_chirho);
                VarBndrChirho::new_chirho(
                    self.ty_var_chirho(binder_chirho.name_chirho),
                    tc_flag_chirho(user_chirho.flag_chirho),
                )
            })
            .collect()
    }

    /// `tcIfaceType`.
    pub(super) fn type_chirho(&self, type_chirho: &IfaceTypeChirho) -> TypeChirho {
        match type_chirho {
            IfaceTypeChirho::IfaceTyVarChirho(name_chirho) => {
                mk_ty_var_ty_chirho(self.ty_var_chirho(*name_chirho))
            }
            IfaceTypeChirho::IfaceLitTyChirho(literal_chirho) => tc_ty_lit_chirho(literal_chirho),
            IfaceTypeChirho::IfaceAppTyChirho(function_chirho, arguments_chirho) => self
                .app_args_chirho(arguments_chirho)
                .into_iter()
                .fold(self.type_chirho(function_chirho), mk_app_ty_chirho),
            IfaceTypeChirho::IfaceFunTyChirho {
                flag_chirho,
                mult_chirho,
                argument_chirho,
                result_chirho,
            } => mk_fun_ty_chirho(
                match flag_chirho {
                    iface_chirho::FunTyFlagChirho::FtfTTChirho => FunTyFlagChirho::FtfTTChirho,
                    iface_chirho::FunTyFlagChirho::FtfTCChirho => FunTyFlagChirho::FtfTCChirho,
                    iface_chirho::FunTyFlagChirho::FtfCTChirho => FunTyFlagChirho::FtfCTChirho,
                    iface_chirho::FunTyFlagChirho::FtfCCChirho => FunTyFlagChirho::FtfCCChirho,
                },
                self.type_chirho(mult_chirho),
                self.type_chirho(argument_chirho),
                self.type_chirho(result_chirho),
            ),
            IfaceTypeChirho::IfaceForAllTyChirho(binder_chirho, body_chirho) => {
                let mut inside_chirho = self.clone();
                let var_chirho = inside_chirho
                    .bind_ty_var_chirho(ty_var_binder_chirho(&binder_chirho.binder_chirho));
                mk_for_all_ty_chirho(
                    VarBndrChirho::new_chirho(
                        var_chirho,
                        tc_flag_chirho(binder_chirho.flag_chirho),
                    ),
                    inside_chirho.type_chirho(body_chirho),
                )
            }
            IfaceTypeChirho::IfaceTyConAppChirho(con_chirho, arguments_chirho) => {
                mk_ty_con_app_chirho(
                    tc_iface_ty_con_chirho(*con_chirho),
                    &self.app_args_chirho(arguments_chirho),
                )
            }
            IfaceTypeChirho::IfaceTupleTyChirho {
                sort_chirho,
                promoted_chirho,
                arguments_chirho,
            } => self.tuple_ty_chirho(*sort_chirho, *promoted_chirho, arguments_chirho),
            IfaceTypeChirho::IfaceCastTyChirho(..) | IfaceTypeChirho::IfaceCoercionTyChirho(_) => {
                panic!("an interface has a coercion in a type")
            }
        }
    }

    /// The type with its head as the interface has it. `mkTyConApp` writes `Type` for
    /// `TYPE LiftedRep`, which would make `Type` stand for itself in its own declaration.
    pub(super) fn type_as_written_chirho(&self, type_chirho: &IfaceTypeChirho) -> TypeChirho {
        match type_chirho {
            IfaceTypeChirho::IfaceTyConAppChirho(con_chirho, arguments_chirho) => {
                ty_con_app_as_written_chirho(
                    tc_iface_ty_con_chirho(*con_chirho),
                    &self.app_args_chirho(arguments_chirho),
                )
            }
            _ => self.type_chirho(type_chirho),
        }
    }

    /// `tcIfaceTupleTy`.
    fn tuple_ty_chirho(
        &self,
        sort_chirho: iface_chirho::TupleSortChirho,
        promoted_chirho: iface_chirho::PromotionFlagChirho,
        arguments_chirho: &IfaceAppArgsChirho,
    ) -> TypeChirho {
        let arguments_chirho = self.app_args_chirho(arguments_chirho);
        let base_chirho = tuple_ty_con_chirho(sort_chirho, arguments_chirho.len());
        match promoted_chirho {
            iface_chirho::PromotionFlagChirho::NotPromotedChirho => {
                mk_ty_con_app_chirho(base_chirho, &arguments_chirho)
            }
            iface_chirho::PromotionFlagChirho::IsPromotedChirho => {
                let con_chirho = base_chirho
                    .ty_con_single_data_con_maybe_chirho()
                    .expect("a tuple type has one constructor");
                let all_chirho: Vec<_> = arguments_chirho
                    .iter()
                    .map(|argument_chirho| type_kind_chirho(*argument_chirho))
                    .chain(arguments_chirho.iter().copied())
                    .collect();
                mk_ty_con_app_chirho(con_chirho.promoted_chirho(), &all_chirho)
            }
        }
    }

    /// `tcIfaceCtxt`, and `tcIfaceType` for each of a list.
    pub(super) fn types_chirho(&self, types_chirho: &[IfaceTypeChirho]) -> Vec<TypeChirho> {
        types_chirho
            .iter()
            .map(|type_chirho| self.type_chirho(type_chirho))
            .collect()
    }

    /// `tcIfaceAppArgs`.
    pub(super) fn app_args_chirho(&self, arguments_chirho: &IfaceAppArgsChirho) -> Vec<TypeChirho> {
        arguments_chirho
            .iter()
            .map(|(type_chirho, _)| self.type_chirho(type_chirho))
            .collect()
    }
}

/// The type variable a binder binds.
pub(super) fn ty_var_binder_chirho(binder_chirho: &IfaceBndrChirho) -> &IfaceTvBndrChirho {
    match binder_chirho {
        IfaceBndrChirho::IfaceTvBndrChirho(binder_chirho) => binder_chirho,
        IfaceBndrChirho::IfaceIdBndrChirho(_) => panic!("an interface binds a coercion variable"),
    }
}

/// The spellings of a type constructor's parameters.
pub(super) fn binder_names_chirho(
    binders_chirho: &[IfaceTyConBinderChirho],
) -> Vec<StringIdChirho> {
    binders_chirho
        .iter()
        .map(|binder_chirho| ty_var_binder_chirho(&binder_chirho.binder_chirho).name_chirho)
        .collect()
}

fn tc_flag_chirho(flag_chirho: iface_chirho::ForAllTyFlagChirho) -> ForAllTyFlagChirho {
    match flag_chirho {
        iface_chirho::ForAllTyFlagChirho::InferredChirho => ForAllTyFlagChirho::INFERRED_CHIRHO,
        iface_chirho::ForAllTyFlagChirho::SpecifiedChirho => ForAllTyFlagChirho::SPECIFIED_CHIRHO,
        iface_chirho::ForAllTyFlagChirho::RequiredChirho => ForAllTyFlagChirho::RequiredChirho,
    }
}

/// `tcIfaceTyLit`.
fn tc_ty_lit_chirho(literal_chirho: &IfaceTyLitChirho) -> TypeChirho {
    match literal_chirho {
        IfaceTyLitChirho::IfaceNumTyLitChirho(digits_chirho) => mk_num_lit_ty_chirho(
            &library_symbol_chirho(*digits_chirho)
                .parse()
                .expect("a number in an interface is digits"),
        ),
        IfaceTyLitChirho::IfaceStrTyLitChirho(text_chirho) => {
            let codes_chirho: Vec<_> = library_symbol_chirho(*text_chirho)
                .chars()
                .map(u32::from)
                .collect();
            mk_str_lit_ty_chirho(&codes_chirho)
        }
        IfaceTyLitChirho::IfaceCharTyLitChirho(character_chirho) => {
            mk_char_lit_ty_chirho(u32::from(*character_chirho))
        }
    }
}

/// `tcIfaceTyCon`: a data constructor's name is the constructor as a type.
pub(super) fn tc_iface_ty_con_chirho(con_chirho: IfaceTyConChirho) -> TyConChirho {
    let name_chirho = library_name_chirho(con_chirho.name_chirho);
    lookup_ty_con_chirho(name_chirho)
        .unwrap_or_else(|| panic!("no library declares the type {name_chirho:?}"))
}

/// `tcIfaceCoAxiom`.
pub(super) fn tc_iface_axiom_chirho(axiom_chirho: NameIdChirho) -> CoAxiomChirho {
    let name_chirho = library_name_chirho(axiom_chirho);
    match lookup_global_chirho(name_chirho) {
        Some(TyThingChirho::ACoAxiomChirho(axiom_chirho)) => axiom_chirho,
        _ => panic!("no library declares the axiom {name_chirho:?}"),
    }
}

/// `tcTupleTyCon`, for a type with so many arguments. An unboxed tuple has the
/// representation of each component as an argument too.
fn tuple_ty_con_chirho(
    sort_chirho: iface_chirho::TupleSortChirho,
    arguments_chirho: usize,
) -> TyConChirho {
    let name_chirho = match sort_chirho {
        iface_chirho::TupleSortChirho::ConstraintTupleChirho => {
            c_tuple_name_chirho(arguments_chirho)
        }
        iface_chirho::TupleSortChirho::BoxedTupleChirho => {
            WiredThingChirho::TupleTyConChirho(BoxityChirho::BoxedChirho, arguments_chirho)
                .name_chirho()
        }
        iface_chirho::TupleSortChirho::UnboxedTupleChirho => {
            WiredThingChirho::TupleTyConChirho(BoxityChirho::UnboxedChirho, arguments_chirho / 2)
                .name_chirho()
        }
    };
    lookup_ty_con_chirho(name_chirho)
        .unwrap_or_else(|| panic!("no library declares the tuple {name_chirho:?}"))
}
