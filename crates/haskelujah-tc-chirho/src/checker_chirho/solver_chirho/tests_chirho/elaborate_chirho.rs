// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Types from text: names are looked up, invisible arguments put in and kinds checked, as
//! `GHC.Tc.Gen.HsType` does it.
//! workflow: next-pipeline-chirho/front-end-chirho/constraint-solver-chirho

use std::collections::HashMap;

use haskelujah_span_chirho::SpanChirho;
use haskelujah_syntax_chirho::hs_chirho::{
    BoxityChirho, NameChirho, OccNameChirho, SpecificityChirho, WiredThingChirho,
};

use super::read_chirho::TermChirho;
use crate::checker_chirho::environment_chirho::{
    lookup_class_chirho, lookup_data_con_chirho, lookup_ty_con_chirho,
};
use crate::checker_chirho::monad_chirho::{TcMChirho, TcResultChirho};
use crate::checker_chirho::things_chirho::builtin_chirho::{
    c_tuple_name_chirho, constraint_kind_chirho, lifted_type_kind_chirho, many_ty_chirho,
    ty_con_chirho, ty_con_ty_chirho,
};
use crate::checker_chirho::things_chirho::{TyConKeyChirho, mk_class_pred_chirho};
use crate::checker_chirho::types_chirho::{
    ForAllTyFlagChirho, FunTyFlagChirho, KindChirho, PiTyBinderChirho, SkolemInfoAnonChirho,
    SkolemInfoChirho, TyVarChirho, TypeChirho, TypeOrConstraintChirho, get_ty_var_maybe_chirho,
    is_constraint_kind_chirho, mk_app_ty_chirho, mk_char_lit_ty_chirho,
    mk_for_all_ty_binders_chirho, mk_for_all_ty_chirho, mk_fun_ty_chirho, mk_num_lit_ty_chirho,
    mk_str_lit_ty_chirho, mk_ty_con_app_chirho, mk_ty_var_ty_chirho, mk_vis_fun_ty_chirho,
    mk_vis_fun_ty_many_chirho, split_pi_ty_maybe_chirho, subst_ty_with_chirho, type_kind_chirho,
};
use crate::checker_chirho::zonk_chirho::zonk_tc_type_chirho;
use crate::rename_chirho::{GlobalRdrEnvChirho, GreChirho};

/// The names that can be written.
#[derive(Clone, Default)]
pub struct NamesChirho {
    pub types_chirho: HashMap<String, NameChirho>,
    /// Constructors, functions and fields.
    pub values_chirho: HashMap<String, NameChirho>,
}

impl NamesChirho {
    /// The constructors, functions and fields in scope.
    pub fn scope_chirho(&self) -> GlobalRdrEnvChirho {
        GlobalRdrEnvChirho::new_chirho(
            self.values_chirho
                .values()
                .map(|name_chirho| GreChirho::exact_imported_chirho(*name_chirho)),
        )
    }
}

/// The type variables in scope, the innermost last.
pub type ScopeChirho = Vec<(String, TyVarChirho)>;

/// What it takes to make sense of a type.
#[derive(Clone, Copy)]
pub struct ElaboratorChirho<'s, 't> {
    pub tc_chirho: TcMChirho<'t>,
    pub names_chirho: &'s NamesChirho,
    pub scope_chirho: &'s [(String, TyVarChirho)],
}

/// The kinds are solved for before the type is used.
pub fn elaborate_chirho(
    tc_chirho: TcMChirho<'_>,
    names_chirho: &NamesChirho,
    scope_chirho: &[(String, TyVarChirho)],
    text_chirho: &str,
    kind_chirho: Option<KindChirho>,
) -> TcResultChirho<TypeChirho> {
    let term_chirho = TermChirho::read_chirho(text_chirho);
    let ty_chirho = tc_chirho.solve_equalities_chirho(|tc_chirho| {
        let elaborator_chirho = ElaboratorChirho {
            tc_chirho,
            names_chirho,
            scope_chirho,
        };
        match kind_chirho {
            Some(kind_chirho) => Ok(elaborator_chirho.check_chirho(&term_chirho, kind_chirho)),
            None => {
                let (ty_chirho, kind_chirho) = elaborator_chirho.infer_chirho(&term_chirho);
                Ok(tc_chirho
                    .tc_inst_invisible_ty_binders_chirho(ty_chirho, kind_chirho)
                    .0)
            }
        }
    })?;
    Ok(zonk_tc_type_chirho(ty_chirho))
}

impl ElaboratorChirho<'_, '_> {
    pub fn check_chirho(self, term_chirho: &TermChirho, kind_chirho: KindChirho) -> TypeChirho {
        if let TermChirho::TupleChirho(parts_chirho) = term_chirho
            && is_constraint_kind_chirho(kind_chirho)
        {
            return self.constraint_tuple_chirho(parts_chirho);
        }
        let (ty_chirho, actual_chirho) = self.infer_chirho(term_chirho);
        let (ty_chirho, actual_chirho) = self
            .tc_chirho
            .tc_inst_invisible_ty_binders_chirho(ty_chirho, actual_chirho);
        self.tc_chirho
            .unify_kind_chirho(None, actual_chirho, kind_chirho);
        ty_chirho
    }

    fn constraint_tuple_chirho(self, parts_chirho: &[TermChirho]) -> TypeChirho {
        let parts_chirho: Vec<TypeChirho> = parts_chirho
            .iter()
            .map(|part_chirho| self.check_chirho(part_chirho, constraint_kind_chirho()))
            .collect();
        let con_chirho = lookup_ty_con_chirho(c_tuple_name_chirho(parts_chirho.len()))
            .expect("a tuple of constraints");
        mk_ty_con_app_chirho(con_chirho, &parts_chirho)
    }

    fn infer_chirho(self, term_chirho: &TermChirho) -> (TypeChirho, KindChirho) {
        let of_type_chirho = |ty_chirho: TypeChirho| (ty_chirho, type_kind_chirho(ty_chirho));
        match term_chirho {
            TermChirho::NameChirho(name_chirho) => of_type_chirho(self.name_chirho(name_chirho)),
            TermChirho::PromotedChirho(name_chirho) => {
                of_type_chirho(self.promoted_chirho(name_chirho))
            }
            TermChirho::NumberChirho(number_chirho) => {
                of_type_chirho(mk_num_lit_ty_chirho(&(*number_chirho).into()))
            }
            TermChirho::TextChirho(text_chirho) => {
                let codes_chirho: Vec<u32> = text_chirho.chars().map(u32::from).collect();
                of_type_chirho(mk_str_lit_ty_chirho(&codes_chirho))
            }
            TermChirho::CharacterChirho(character_chirho) => {
                of_type_chirho(mk_char_lit_ty_chirho(u32::from(*character_chirho)))
            }
            TermChirho::ApplyChirho(..) => {
                let (function_chirho, arguments_chirho) = term_chirho.split_chirho();
                self.apply_chirho(function_chirho, &arguments_chirho)
            }
            TermChirho::ListChirho(element_chirho) => {
                let element_chirho = self.check_chirho(element_chirho, lifted_type_kind_chirho());
                (
                    mk_ty_con_app_chirho(
                        ty_con_chirho(TyConKeyChirho::ListKeyChirho),
                        &[element_chirho],
                    ),
                    lifted_type_kind_chirho(),
                )
            }
            TermChirho::TupleChirho(parts_chirho) => {
                let kinded_chirho: Vec<_> = parts_chirho
                    .iter()
                    .map(|part_chirho| self.infer_chirho(part_chirho))
                    .collect();
                if kinded_chirho.iter().any(|(_, kind_chirho)| {
                    is_constraint_kind_chirho(zonk_tc_type_chirho(*kind_chirho))
                }) {
                    return (
                        self.constraint_tuple_chirho(parts_chirho),
                        constraint_kind_chirho(),
                    );
                }
                let parts_chirho: Vec<TypeChirho> = kinded_chirho
                    .into_iter()
                    .map(|(ty_chirho, kind_chirho)| {
                        self.tc_chirho.unify_kind_chirho(
                            None,
                            kind_chirho,
                            lifted_type_kind_chirho(),
                        );
                        ty_chirho
                    })
                    .collect();
                let name_chirho = WiredThingChirho::TupleTyConChirho(
                    BoxityChirho::BoxedChirho,
                    parts_chirho.len(),
                )
                .name_chirho();
                let con_chirho = lookup_ty_con_chirho(name_chirho).expect("a tuple");
                (
                    mk_ty_con_app_chirho(con_chirho, &parts_chirho),
                    lifted_type_kind_chirho(),
                )
            }
            TermChirho::FunctionChirho(mult_chirho, argument_chirho, result_chirho) => {
                let mult_chirho = match mult_chirho.as_deref() {
                    None => many_ty_chirho(),
                    Some(TermChirho::NumberChirho(1)) => {
                        ty_con_ty_chirho(TyConKeyChirho::OneKeyChirho)
                    }
                    Some(mult_chirho) => self.check_chirho(
                        mult_chirho,
                        ty_con_ty_chirho(TyConKeyChirho::MultiplicityKeyChirho),
                    ),
                };
                let argument_chirho = self.value_type_chirho(argument_chirho);
                let result_chirho = self.value_type_chirho(result_chirho);
                (
                    mk_vis_fun_ty_chirho(mult_chirho, argument_chirho, result_chirho),
                    lifted_type_kind_chirho(),
                )
            }
            TermChirho::ContextChirho(context_chirho, body_chirho) => {
                let theta_chirho: Vec<TypeChirho> = context_chirho
                    .iter()
                    .map(|part_chirho| self.check_chirho(part_chirho, constraint_kind_chirho()))
                    .collect();
                let (body_chirho, kind_chirho) = self.infer_chirho(body_chirho);
                // The kind says which arrow it is; the body's own kind may still have to be zonked.
                let sort_chirho = if is_constraint_kind_chirho(zonk_tc_type_chirho(kind_chirho)) {
                    TypeOrConstraintChirho::ConstraintLikeChirho
                } else {
                    TypeOrConstraintChirho::TypeLikeChirho
                };
                let flag_chirho = FunTyFlagChirho::invis_arg_chirho(sort_chirho);
                let ty_chirho =
                    theta_chirho
                        .into_iter()
                        .rev()
                        .fold(body_chirho, |body_chirho, pred_chirho| {
                            mk_fun_ty_chirho(
                                flag_chirho,
                                many_ty_chirho(),
                                pred_chirho,
                                body_chirho,
                            )
                        });
                (ty_chirho, kind_chirho)
            }
            TermChirho::QuantifiedChirho(is_required_chirho, binders_chirho, body_chirho) => {
                let level_chirho = self.tc_chirho.level_chirho().push_chirho();
                self.tc_chirho.set_level_chirho(level_chirho, |tc_chirho| {
                    ElaboratorChirho { tc_chirho, ..self }.quantified_chirho(
                        *is_required_chirho,
                        binders_chirho,
                        body_chirho,
                    )
                })
            }
            TermChirho::ParameterChirho(name_chirho, ty_chirho) => {
                let codes_chirho: Vec<u32> = name_chirho.chars().map(u32::from).collect();
                let ty_chirho = self.check_chirho(ty_chirho, lifted_type_kind_chirho());
                let class_chirho = lookup_class_chirho(TyConKeyChirho::IpKeyChirho.name_chirho())
                    .expect("the class IP");
                (
                    mk_class_pred_chirho(
                        class_chirho,
                        &[mk_str_lit_ty_chirho(&codes_chirho), ty_chirho],
                    ),
                    constraint_kind_chirho(),
                )
            }
            TermChirho::SignatureChirho(term_chirho, kind_chirho) => {
                let kind_chirho = self.check_chirho(kind_chirho, lifted_type_kind_chirho());
                (self.check_chirho(term_chirho, kind_chirho), kind_chirho)
            }
        }
    }

    /// `forall`, with the level that its variables have.
    fn quantified_chirho(
        self,
        is_required_chirho: bool,
        binders_chirho: &[TermChirho],
        body_chirho: &TermChirho,
    ) -> (TypeChirho, KindChirho) {
        let mut scope_chirho = self.scope_chirho.to_vec();
        let outside_chirho = scope_chirho.len();
        for binder_chirho in binders_chirho {
            let (text_chirho, kind_chirho) = binder_chirho.binder_chirho();
            let inner_chirho = ElaboratorChirho {
                scope_chirho: &scope_chirho,
                ..self
            };
            let kind_chirho = match kind_chirho {
                Some(kind_chirho) => {
                    inner_chirho.check_chirho(kind_chirho, lifted_type_kind_chirho())
                }
                None => self.tc_chirho.new_meta_kind_var_chirho(),
            };
            let name_chirho = NameChirho::internal_chirho(
                OccNameChirho::tv_chirho(text_chirho),
                SpanChirho::DUMMY_CHIRHO,
            );
            let info_chirho = SkolemInfoChirho::new_chirho(SkolemInfoAnonChirho::UnkSkolChirho);
            let var_chirho =
                self.tc_chirho
                    .new_skolem_ty_var_chirho(info_chirho, name_chirho, kind_chirho);
            scope_chirho.push((text_chirho.to_owned(), var_chirho));
        }
        let inner_chirho = ElaboratorChirho {
            scope_chirho: &scope_chirho,
            ..self
        };
        let (body_chirho, kind_chirho) = inner_chirho.infer_chirho(body_chirho);
        let vars_chirho: Vec<TyVarChirho> = scope_chirho[outside_chirho..]
            .iter()
            .map(|(_, var_chirho)| *var_chirho)
            .collect();
        let flag_chirho = if is_required_chirho {
            ForAllTyFlagChirho::RequiredChirho
        } else {
            ForAllTyFlagChirho::InvisibleChirho(SpecificityChirho::SpecifiedChirho)
        };
        let ty_chirho = mk_for_all_ty_binders_chirho(flag_chirho, &vars_chirho)
            .into_iter()
            .rev()
            .fold(body_chirho, |body_chirho, binder_chirho| {
                mk_for_all_ty_chirho(binder_chirho, body_chirho)
            });
        (ty_chirho, kind_chirho)
    }

    /// The argument or the result of a function, of any representation.
    fn value_type_chirho(self, term_chirho: &TermChirho) -> TypeChirho {
        self.check_chirho(term_chirho, self.tc_chirho.new_open_type_kind_chirho())
    }

    /// `tcInferTyApps`.
    fn apply_chirho(
        self,
        function_chirho: &TermChirho,
        arguments_chirho: &[&TermChirho],
    ) -> (TypeChirho, KindChirho) {
        let (mut function_chirho, mut kind_chirho) = self.infer_chirho(function_chirho);
        for argument_chirho in arguments_chirho {
            (function_chirho, kind_chirho) = self
                .tc_chirho
                .tc_inst_invisible_ty_binders_chirho(function_chirho, kind_chirho);
            kind_chirho = zonk_tc_type_chirho(kind_chirho);
            if get_ty_var_maybe_chirho(kind_chirho).is_some() {
                // `matchExpectedFunKind`.
                let of_function_chirho = mk_vis_fun_ty_many_chirho(
                    self.tc_chirho.new_meta_kind_var_chirho(),
                    self.tc_chirho.new_meta_kind_var_chirho(),
                );
                self.tc_chirho
                    .unify_kind_chirho(None, kind_chirho, of_function_chirho);
                kind_chirho = of_function_chirho;
            }
            let (binder_chirho, rest_chirho) = split_pi_ty_maybe_chirho(kind_chirho)
                .unwrap_or_else(|| {
                    panic!("{function_chirho:?} :: {kind_chirho:?} takes no argument")
                });
            match binder_chirho {
                PiTyBinderChirho::AnonChirho(argument_kind_chirho, _) => {
                    let argument_chirho = self
                        .check_chirho(argument_chirho, argument_kind_chirho.scaled_thing_chirho);
                    function_chirho = mk_app_ty_chirho(function_chirho, argument_chirho);
                    kind_chirho = rest_chirho;
                }
                PiTyBinderChirho::NamedChirho(binder_chirho) => {
                    let argument_chirho =
                        self.check_chirho(argument_chirho, binder_chirho.kind_chirho());
                    function_chirho = mk_app_ty_chirho(function_chirho, argument_chirho);
                    kind_chirho = subst_ty_with_chirho(
                        &[binder_chirho.var_chirho],
                        &[argument_chirho],
                        rest_chirho,
                    );
                }
            }
        }
        (function_chirho, kind_chirho)
    }

    fn name_chirho(self, text_chirho: &str) -> TypeChirho {
        if let Some((_, var_chirho)) = self
            .scope_chirho
            .iter()
            .rev()
            .find(|(name_chirho, _)| name_chirho == text_chirho)
        {
            return mk_ty_var_ty_chirho(*var_chirho);
        }
        if let Some(name_chirho) = self.names_chirho.types_chirho.get(text_chirho) {
            let con_chirho = lookup_ty_con_chirho(*name_chirho)
                .unwrap_or_else(|| panic!("{name_chirho:?} is not declared"));
            return mk_ty_con_app_chirho(con_chirho, &[]);
        }
        self.promoted_chirho(text_chirho)
    }

    fn promoted_chirho(self, text_chirho: &str) -> TypeChirho {
        let name_chirho = self
            .names_chirho
            .values_chirho
            .get(text_chirho)
            .unwrap_or_else(|| panic!("{text_chirho} is not in scope"));
        let con_chirho = lookup_data_con_chirho(*name_chirho)
            .unwrap_or_else(|| panic!("{name_chirho:?} is no constructor"));
        mk_ty_con_app_chirho(con_chirho.promoted_chirho(), &[])
    }
}
