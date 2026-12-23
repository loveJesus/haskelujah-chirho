// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Whether a variable may stand for a type: the occurs check, levels, concreteness and
//! foralls. The last part of `compiler/GHC/Tc/Utils/Unify.hs` of GHC 9.14.1.
//! workflow: next-pipeline-chirho/front-end-chirho/constraint-solver-chirho

use crate::checker_chirho::constraint_chirho::{
    CheckTyEqResultChirho, CoercionChirho, CtChirho, CtEvidenceChirho, CtOriginChirho,
    FixedRuntimeRepOriginChirho, ReductionChirho,
};
use crate::checker_chirho::monad_chirho::TcMChirho;
use crate::checker_chirho::things_chirho::{
    CanEqLhsChirho, EqRelChirho, TyConChirho, mk_nom_eq_pred_chirho,
};
use crate::checker_chirho::types_chirho::{
    MetaInfoChirho, TcLevelChirho, TyVarChirho, TyVarSetChirho, TypeChirho, TypeNodeChirho,
    any_free_vars_of_type_chirho, get_ty_var_maybe_chirho, mk_app_ty_chirho, mk_app_tys_chirho,
    mk_fun_ty_chirho, mk_ty_con_app_chirho, mk_ty_var_ty_chirho, rewriter_view_chirho,
    tc_eq_ty_con_apps_chirho, ty_co_vars_of_type_chirho, type_kind_chirho,
};
use crate::checker_chirho::zonk_chirho::write_meta_ty_var_chirho;

/// `UnifyCheckCaller`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum UnifyCheckCallerChirho {
    UcOnTheFlyChirho,
    UcQuickLookChirho,
    UcSolverChirho,
}

/// `SimpleUnifyResult`.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum SimpleUnifyResultChirho {
    SucCannotUnifyChirho,
    SucNotSureChirho,
    SucCanUnifyChirho,
}

/// `mkOccFolders`: whether the variable is free in the type, or in a kind of a variable that
/// is.
pub fn occurs_in_chirho(var_chirho: TyVarChirho, ty_chirho: TypeChirho) -> bool {
    any_free_vars_of_type_chirho(
        &mut |other_chirho| {
            other_chirho == var_chirho || occurs_in_chirho(var_chirho, other_chirho.kind_chirho())
        },
        ty_chirho,
    )
}

/// `touchabilityTest`: no given equality came between the variable's level and here.
pub fn touchability_test_chirho(
    given_eq_level_chirho: TcLevelChirho,
    var_chirho: TyVarChirho,
) -> bool {
    var_chirho.meta_chirho().is_some_and(|meta_chirho| {
        meta_chirho
            .mtv_tclvl_chirho
            .deeper_than_or_same_chirho(given_eq_level_chirho)
    })
}

/// `checkTopShape`.
pub fn check_top_shape_chirho(info_chirho: MetaInfoChirho, ty_chirho: TypeChirho) -> bool {
    match info_chirho {
        MetaInfoChirho::TyVarTvChirho => {
            get_ty_var_maybe_chirho(ty_chirho).is_some_and(|var_chirho| {
                var_chirho.meta_chirho().is_none_or(|meta_chirho| {
                    matches!(meta_chirho.mtv_info_chirho, MetaInfoChirho::TyVarTvChirho)
                })
            })
        }
        MetaInfoChirho::CycleBreakerTvChirho => false,
        _ => true,
    }
}

/// `simpleUnifyCheck`: a quick answer that changes nothing.
pub fn simple_unify_check_chirho(
    caller_chirho: UnifyCheckCallerChirho,
    given_eq_level_chirho: TcLevelChirho,
    lhs_chirho: TyVarChirho,
    rhs_chirho: TypeChirho,
) -> SimpleUnifyResultChirho {
    let Some(meta_chirho) = lhs_chirho.meta_chirho() else {
        return SimpleUnifyResultChirho::SucCannotUnifyChirho;
    };
    if !touchability_test_chirho(given_eq_level_chirho, lhs_chirho)
        || !check_top_shape_chirho(meta_chirho.mtv_info_chirho, rhs_chirho)
    {
        return SimpleUnifyResultChirho::SucCannotUnifyChirho;
    }
    let check_chirho = SimpleCheckChirho {
        lhs_chirho,
        level_chirho: meta_chirho.mtv_tclvl_chirho,
        concrete_chirho: lhs_chirho.is_concrete_ty_var_chirho(),
        forall_ok_chirho: match caller_chirho {
            UnifyCheckCallerChirho::UcQuickLookChirho => lhs_chirho.is_ql_inst_ty_var_chirho(),
            _ => matches!(
                meta_chirho.mtv_info_chirho,
                MetaInfoChirho::RuntimeUnkTvChirho
            ),
        },
        fam_ok_chirho: caller_chirho != UnifyCheckCallerChirho::UcOnTheFlyChirho,
    };
    if check_chirho.rhs_is_ok_chirho(rhs_chirho) {
        SimpleUnifyResultChirho::SucCanUnifyChirho
    } else {
        SimpleUnifyResultChirho::SucNotSureChirho
    }
}

struct SimpleCheckChirho {
    lhs_chirho: TyVarChirho,
    level_chirho: TcLevelChirho,
    concrete_chirho: bool,
    forall_ok_chirho: bool,
    fam_ok_chirho: bool,
}

impl SimpleCheckChirho {
    fn rhs_is_ok_chirho(&self, ty_chirho: TypeChirho) -> bool {
        match ty_chirho.node_chirho() {
            TypeNodeChirho::TyVarTyChirho(var_chirho) => {
                var_chirho != self.lhs_chirho
                    && !var_chirho
                        .level_chirho()
                        .strictly_deeper_than_chirho(self.level_chirho)
                    && (!self.concrete_chirho || var_chirho.is_concrete_ty_var_chirho())
                    && !occurs_in_chirho(self.lhs_chirho, var_chirho.kind_chirho())
            }
            TypeNodeChirho::FunTyChirho {
                ft_af_chirho,
                ft_mult_chirho,
                ft_arg_chirho,
                ft_res_chirho,
            } => {
                (self.forall_ok_chirho || ft_af_chirho.is_visible_chirho())
                    && self.rhs_is_ok_chirho(ft_mult_chirho)
                    && self.rhs_is_ok_chirho(ft_arg_chirho)
                    && self.rhs_is_ok_chirho(ft_res_chirho)
            }
            TypeNodeChirho::TyConAppChirho(con_chirho, args_chirho) => {
                (!self.concrete_chirho || con_chirho.is_concrete_ty_con_chirho())
                    && (self.forall_ok_chirho || con_chirho.is_tau_ty_con_chirho())
                    && (self.fam_ok_chirho || con_chirho.is_fam_free_ty_con_chirho())
                    && args_chirho
                        .iter()
                        .all(|arg_chirho| self.rhs_is_ok_chirho(*arg_chirho))
            }
            TypeNodeChirho::ForAllTyChirho(binder_chirho, body_chirho) => {
                self.forall_ok_chirho
                    && self.rhs_is_ok_chirho(binder_chirho.kind_chirho())
                    && (binder_chirho.var_chirho == self.lhs_chirho
                        || self.rhs_is_ok_chirho(body_chirho))
            }
            TypeNodeChirho::AppTyChirho(function_chirho, argument_chirho) => {
                self.rhs_is_ok_chirho(function_chirho) && self.rhs_is_ok_chirho(argument_chirho)
            }
            TypeNodeChirho::LitTyChirho(_) => true,
        }
    }
}

/// `TyEqFlags`: what the right side of an equality has to satisfy.
#[derive(Clone, Copy, Debug)]
pub struct TyEqFlagsChirho<'a> {
    pub tef_lhs_chirho: TyEqLhsChirho,
    pub tef_fam_app_chirho: TyEqFamAppChirho<'a>,
}

/// The constructors of `TyEqFlags`.
#[derive(Clone, Copy, Debug)]
pub enum TyEqLhsChirho {
    /// `TEFTyFam`: the left side, and the problem when it occurs in the right one.
    TefTyFamChirho(TyConChirho, &'static [TypeChirho], CheckTyEqResultChirho),
    TefTyVarChirho {
        /// `OccursCheck`.
        occurs_chirho: Option<(TyVarChirho, CheckTyEqResultChirho)>,
        level_chirho: LevelCheckChirho,
        concrete_chirho: ConcreteCheckChirho,
    },
}

/// `TyEqFamApp`: what to do at a type family that is a problem.
#[derive(Clone, Copy, Debug)]
pub enum TyEqFamAppChirho<'a> {
    /// Look inside.
    TefaRecurseChirho,
    /// `BreakGiven`: a cycle breaker takes its place.
    BreakGivenChirho,
    /// `BreakWanted`: a new variable takes its place, with a new wanted equality.
    BreakWantedChirho(&'a CtEvidenceChirho, TyVarChirho),
}

/// `LevelCheck`.
#[derive(Clone, Copy, Debug)]
pub enum LevelCheckChirho {
    LcNoneChirho,
    LcCheckChirho {
        level_chirho: TcLevelChirho,
        lenient_chirho: bool,
    },
    /// Deeper variables are promoted; `deep` for those under type families, too.
    LcPromoteChirho {
        level_chirho: TcLevelChirho,
        deep_chirho: bool,
    },
}

/// `ConcreteCheck`.
#[derive(Clone, Copy, Debug)]
pub enum ConcreteCheckChirho {
    CcNoneChirho,
    CcCheckChirho,
    CcPromoteChirho(&'static FixedRuntimeRepOriginChirho),
}

impl ConcreteCheckChirho {
    /// `mkConcreteCheck`.
    fn promoting_chirho(lhs_chirho: TyVarChirho) -> Self {
        lhs_chirho
            .concrete_origin_chirho()
            .map_or(Self::CcNoneChirho, Self::CcPromoteChirho)
    }

    /// `wantConcreteCheck`.
    fn is_wanted_chirho(self) -> bool {
        !matches!(self, Self::CcNoneChirho)
    }
}

impl<'a> TyEqFlagsChirho<'a> {
    /// `notUnifying_TEFTask`.
    pub fn not_unifying_chirho(
        lhs_chirho: CanEqLhsChirho,
        problem_chirho: CheckTyEqResultChirho,
    ) -> Self {
        let tef_lhs_chirho = match lhs_chirho {
            CanEqLhsChirho::TyFamLhsChirho(con_chirho, args_chirho) => {
                TyEqLhsChirho::TefTyFamChirho(con_chirho, args_chirho, problem_chirho)
            }
            CanEqLhsChirho::TyVarLhsChirho(var_chirho) => TyEqLhsChirho::TefTyVarChirho {
                occurs_chirho: Some((var_chirho, problem_chirho)),
                level_chirho: LevelCheckChirho::LcNoneChirho,
                concrete_chirho: ConcreteCheckChirho::CcNoneChirho,
            },
        };
        Self {
            tef_lhs_chirho,
            tef_fam_app_chirho: TyEqFamAppChirho::TefaRecurseChirho,
        }
    }

    fn unifying_chirho(
        lhs_chirho: TyVarChirho,
        deep_chirho: bool,
        tef_fam_app_chirho: TyEqFamAppChirho<'a>,
    ) -> Self {
        Self {
            tef_lhs_chirho: TyEqLhsChirho::TefTyVarChirho {
                occurs_chirho: Some((lhs_chirho, CheckTyEqResultChirho::INSOLUBLE_OCCURS_CHIRHO)),
                level_chirho: LevelCheckChirho::LcPromoteChirho {
                    level_chirho: lhs_chirho.level_chirho(),
                    deep_chirho,
                },
                concrete_chirho: ConcreteCheckChirho::promoting_chirho(lhs_chirho),
            },
            tef_fam_app_chirho,
        }
    }

    /// `unifyingLHSMetaTyVar_TEFTask`.
    pub fn unifying_lhs_meta_ty_var_chirho(
        evidence_chirho: &'a CtEvidenceChirho,
        lhs_chirho: TyVarChirho,
    ) -> Self {
        let breaker_chirho = TyEqFamAppChirho::BreakWantedChirho(evidence_chirho, lhs_chirho);
        Self::unifying_chirho(
            lhs_chirho,
            false,
            breaker_chirho.unless_cyclic_chirho(evidence_chirho, EqRelChirho::NomEqChirho),
        )
    }

    /// `defaulting_TEFTask`.
    pub fn defaulting_chirho(lhs_chirho: TyVarChirho) -> Self {
        Self::unifying_chirho(lhs_chirho, true, TyEqFamAppChirho::TefaRecurseChirho)
    }

    /// `pureTyEqFlags_LHSMetaTyVar`: with these the check changes nothing.
    pub fn pure_lhs_meta_ty_var_chirho(lhs_chirho: TyVarChirho) -> Self {
        Self {
            tef_lhs_chirho: TyEqLhsChirho::TefTyVarChirho {
                occurs_chirho: Some((lhs_chirho, CheckTyEqResultChirho::INSOLUBLE_OCCURS_CHIRHO)),
                level_chirho: LevelCheckChirho::LcCheckChirho {
                    level_chirho: lhs_chirho.level_chirho(),
                    lenient_chirho: true,
                },
                concrete_chirho: if lhs_chirho.is_concrete_ty_var_chirho() {
                    ConcreteCheckChirho::CcCheckChirho
                } else {
                    ConcreteCheckChirho::CcNoneChirho
                },
            },
            tef_fam_app_chirho: TyEqFamAppChirho::TefaRecurseChirho,
        }
    }

    /// Only for making a type concrete.
    pub fn concrete_chirho(origin_chirho: &'static FixedRuntimeRepOriginChirho) -> Self {
        Self {
            tef_lhs_chirho: TyEqLhsChirho::TefTyVarChirho {
                occurs_chirho: None,
                level_chirho: LevelCheckChirho::LcNoneChirho,
                concrete_chirho: ConcreteCheckChirho::CcPromoteChirho(origin_chirho),
            },
            tef_fam_app_chirho: TyEqFamAppChirho::TefaRecurseChirho,
        }
    }

    /// `tefConcrete`.
    fn wants_concrete_chirho(&self) -> bool {
        matches!(self.tef_lhs_chirho, TyEqLhsChirho::TefTyVarChirho { concrete_chirho, .. } if concrete_chirho.is_wanted_chirho())
    }

    /// `famAppArgFlags`: under a type family an occurrence may go away by reduction, and
    /// deeper variables stay.
    fn for_family_args_chirho(self) -> Self {
        let tef_lhs_chirho = match self.tef_lhs_chirho {
            TyEqLhsChirho::TefTyFamChirho(con_chirho, args_chirho, _) => {
                TyEqLhsChirho::TefTyFamChirho(
                    con_chirho,
                    args_chirho,
                    CheckTyEqResultChirho::SOLUBLE_OCCURS_CHIRHO,
                )
            }
            TyEqLhsChirho::TefTyVarChirho {
                occurs_chirho,
                level_chirho,
                concrete_chirho,
            } => TyEqLhsChirho::TefTyVarChirho {
                occurs_chirho: occurs_chirho.map(|(var_chirho, _)| {
                    (var_chirho, CheckTyEqResultChirho::SOLUBLE_OCCURS_CHIRHO)
                }),
                level_chirho: match level_chirho {
                    LevelCheckChirho::LcPromoteChirho {
                        level_chirho,
                        deep_chirho: false,
                    } => LevelCheckChirho::LcCheckChirho {
                        level_chirho,
                        lenient_chirho: false,
                    },
                    level_chirho => level_chirho,
                },
                concrete_chirho,
            },
        };
        Self {
            tef_lhs_chirho,
            tef_fam_app_chirho: TyEqFamAppChirho::TefaRecurseChirho,
        }
    }
}

impl TyEqFamAppChirho<'_> {
    /// `mkTEFA_Break`: an equality that comes from breaking a cycle breaks no more.
    #[must_use]
    pub fn unless_cyclic_chirho(
        self,
        evidence_chirho: &CtEvidenceChirho,
        eq_rel_chirho: EqRelChirho,
    ) -> Self {
        let from_breaker_chirho = matches!(
            **evidence_chirho.origin_chirho(),
            CtOriginChirho::CycleBreakerOriginChirho(_)
        );
        if eq_rel_chirho == EqRelChirho::NomEqChirho && !from_breaker_chirho {
            self
        } else {
            Self::TefaRecurseChirho
        }
    }
}

/// `TyVarCheckResult`: every problem, or how the variable is to be promoted, if at all.
type TyVarCheckChirho = Result<Option<PromotionChirho>, CheckTyEqResultChirho>;

/// `TyVarCheck_Promote`: the level to go down to and why the variable has to be concrete.
#[derive(Clone, Copy, Default)]
struct PromotionChirho {
    level_chirho: Option<TcLevelChirho>,
    origin_chirho: Option<&'static FixedRuntimeRepOriginChirho>,
}

/// `(<>)` of `TyVarCheckResult`.
fn both_checks_chirho(
    left_chirho: TyVarCheckChirho,
    right_chirho: TyVarCheckChirho,
) -> TyVarCheckChirho {
    let (left_chirho, right_chirho) = match (left_chirho, right_chirho) {
        (Err(left_chirho), Err(right_chirho)) => return Err(left_chirho.and_chirho(right_chirho)),
        (left_chirho, right_chirho) => (left_chirho?, right_chirho?),
    };
    let (Some(left_chirho), Some(right_chirho)) = (left_chirho, right_chirho) else {
        return Ok(left_chirho.or(right_chirho));
    };
    Ok(Some(PromotionChirho {
        level_chirho: match (left_chirho.level_chirho, right_chirho.level_chirho) {
            (Some(left_chirho), Some(right_chirho)) => Some(left_chirho.min_chirho(right_chirho)),
            (left_chirho, right_chirho) => left_chirho.or(right_chirho),
        },
        origin_chirho: left_chirho.origin_chirho.or(right_chirho.origin_chirho),
    }))
}

/// `PuResult`: the right side with its type families broken, or every problem it has.
pub type PuResultChirho = Result<ReductionChirho, CheckTyEqResultChirho>;

/// `checkTyEqRhs` with what it makes on the way. After a problem the constraints are to be
/// thrown away.
pub struct TyEqCheckerChirho<'a> {
    tc_chirho: TcMChirho<'a>,
    /// Cycle breakers for givens, with what each stands for.
    pub cycle_breakers_chirho: Vec<(TyVarChirho, TypeChirho)>,
    /// New wanted equalities.
    pub cts_chirho: Vec<CtChirho>,
}

impl<'a> TyEqCheckerChirho<'a> {
    pub fn new_chirho(tc_chirho: TcMChirho<'a>) -> Self {
        Self {
            tc_chirho,
            cycle_breakers_chirho: Vec::new(),
            cts_chirho: Vec::new(),
        }
    }

    /// `checkTyEqRhs`.
    pub fn check_ty_eq_rhs_chirho(
        &mut self,
        flags_chirho: &TyEqFlagsChirho<'_>,
        rhs_chirho: TypeChirho,
    ) -> PuResultChirho {
        match CanEqLhsChirho::new_family_chirho(rhs_chirho) {
            Some(CanEqLhsChirho::TyFamLhsChirho(con_chirho, args_chirho))
                if !flags_chirho.wants_concrete_chirho() =>
            {
                self.recurse_into_family_chirho(flags_chirho, con_chirho, args_chirho)
            }
            _ => self.check_chirho(flags_chirho, rhs_chirho),
        }
    }

    /// `check_ty_eq_rhs`.
    fn check_chirho(
        &mut self,
        flags_chirho: &TyEqFlagsChirho<'_>,
        ty_chirho: TypeChirho,
    ) -> PuResultChirho {
        match ty_chirho.node_chirho() {
            TypeNodeChirho::LitTyChirho(_) => Ok(ReductionChirho::refl_chirho(ty_chirho)),
            TypeNodeChirho::TyConAppChirho(con_chirho, args_chirho) => {
                self.check_ty_con_app_chirho(flags_chirho, ty_chirho, con_chirho, args_chirho)
            }
            TypeNodeChirho::TyVarTyChirho(var_chirho) => {
                self.check_ty_var_chirho(flags_chirho, var_chirho)
            }
            TypeNodeChirho::FunTyChirho {
                ft_af_chirho,
                ft_mult_chirho,
                ft_arg_chirho,
                ft_res_chirho,
            } => {
                if ft_af_chirho.is_invisible_chirho() {
                    return Err(CheckTyEqResultChirho::IMPREDICATIVE_CHIRHO);
                }
                let (co_chirho, parts_chirho) = self.check_all_chirho(
                    flags_chirho,
                    &[ft_mult_chirho, ft_arg_chirho, ft_res_chirho],
                )?;
                Ok(ReductionChirho::new_chirho(
                    co_chirho,
                    mk_fun_ty_chirho(
                        ft_af_chirho,
                        parts_chirho[0],
                        parts_chirho[1],
                        parts_chirho[2],
                    ),
                ))
            }
            TypeNodeChirho::AppTyChirho(function_chirho, argument_chirho) => {
                let (co_chirho, parts_chirho) =
                    self.check_all_chirho(flags_chirho, &[function_chirho, argument_chirho])?;
                Ok(ReductionChirho::new_chirho(
                    co_chirho,
                    mk_app_ty_chirho(parts_chirho[0], parts_chirho[1]),
                ))
            }
            TypeNodeChirho::ForAllTyChirho(..) => Err(CheckTyEqResultChirho::IMPREDICATIVE_CHIRHO),
        }
    }

    /// `mapCheck`: all of them are looked at, so that every problem is known.
    fn check_all_chirho(
        &mut self,
        flags_chirho: &TyEqFlagsChirho<'_>,
        types_chirho: &[TypeChirho],
    ) -> Result<(CoercionChirho, Vec<TypeChirho>), CheckTyEqResultChirho> {
        let mut problems_chirho = CheckTyEqResultChirho::OK_CHIRHO;
        let mut whole_chirho = CoercionChirho::ReflChirho;
        let mut checked_chirho = Vec::with_capacity(types_chirho.len());
        for ty_chirho in types_chirho {
            match self.check_chirho(flags_chirho, *ty_chirho) {
                Ok(reduction_chirho) => {
                    whole_chirho = whole_chirho.and_chirho(&reduction_chirho.rd_co_chirho);
                    checked_chirho.push(reduction_chirho.rd_type_chirho);
                }
                Err(problem_chirho) => problems_chirho = problems_chirho.and_chirho(problem_chirho),
            }
        }
        if problems_chirho.is_ok_chirho() {
            Ok((whole_chirho, checked_chirho))
        } else {
            Err(problems_chirho)
        }
    }

    /// `checkTyConApp`.
    fn check_ty_con_app_chirho(
        &mut self,
        flags_chirho: &TyEqFlagsChirho<'_>,
        ty_chirho: TypeChirho,
        con_chirho: TyConChirho,
        args_chirho: &'static [TypeChirho],
    ) -> PuResultChirho {
        if con_chirho.is_type_family_ty_con_chirho() {
            let arity_chirho = con_chirho.ty_con_arity_chirho();
            if args_chirho.len() == arity_chirho {
                return self.check_fam_app_chirho(flags_chirho, ty_chirho, con_chirho, args_chirho);
            }
            let (fun_args_chirho, extra_chirho) = args_chirho.split_at(arity_chirho);
            let application_chirho = mk_ty_con_app_chirho(con_chirho, fun_args_chirho);
            let function_chirho = self.check_fam_app_chirho(
                flags_chirho,
                application_chirho,
                con_chirho,
                fun_args_chirho,
            );
            let extra_chirho = self.check_all_chirho(flags_chirho, extra_chirho);
            return match (function_chirho, extra_chirho) {
                (Ok(function_chirho), Ok((co_chirho, extra_chirho))) => {
                    Ok(ReductionChirho::new_chirho(
                        function_chirho.rd_co_chirho.and_chirho(&co_chirho),
                        mk_app_tys_chirho(function_chirho.rd_type_chirho, &extra_chirho),
                    ))
                }
                (Err(left_chirho), Err(right_chirho)) => Err(left_chirho.and_chirho(right_chirho)),
                (Err(problem_chirho), _) | (_, Err(problem_chirho)) => Err(problem_chirho),
            };
        }
        if let Some(expanded_chirho) = rewriter_view_chirho(ty_chirho) {
            return self.check_chirho(flags_chirho, expanded_chirho);
        }
        if !con_chirho.is_tau_ty_con_chirho() {
            return Err(CheckTyEqResultChirho::IMPREDICATIVE_CHIRHO);
        }
        if flags_chirho.wants_concrete_chirho() && !con_chirho.is_concrete_ty_con_chirho() {
            return Err(CheckTyEqResultChirho::CONCRETE_CHIRHO);
        }
        self.recurse_into_ty_con_app_chirho(flags_chirho, con_chirho, args_chirho)
    }

    /// `recurseIntoTyConApp`.
    fn recurse_into_ty_con_app_chirho(
        &mut self,
        flags_chirho: &TyEqFlagsChirho<'_>,
        con_chirho: TyConChirho,
        args_chirho: &[TypeChirho],
    ) -> PuResultChirho {
        let (co_chirho, args_chirho) = self.check_all_chirho(flags_chirho, args_chirho)?;
        Ok(ReductionChirho::new_chirho(
            co_chirho,
            mk_ty_con_app_chirho(con_chirho, &args_chirho),
        ))
    }

    /// `recurseIntoFamTyConApp`.
    fn recurse_into_family_chirho(
        &mut self,
        flags_chirho: &TyEqFlagsChirho<'_>,
        con_chirho: TyConChirho,
        args_chirho: &[TypeChirho],
    ) -> PuResultChirho {
        self.recurse_into_ty_con_app_chirho(
            &flags_chirho.for_family_args_chirho(),
            con_chirho,
            args_chirho,
        )
    }

    /// `checkFamApp`.
    fn check_fam_app_chirho(
        &mut self,
        flags_chirho: &TyEqFlagsChirho<'_>,
        application_chirho: TypeChirho,
        con_chirho: TyConChirho,
        args_chirho: &'static [TypeChirho],
    ) -> PuResultChirho {
        let problem_chirho = match flags_chirho.tef_lhs_chirho {
            TyEqLhsChirho::TefTyFamChirho(lhs_con_chirho, lhs_args_chirho, problem_chirho)
                if tc_eq_ty_con_apps_chirho(
                    (lhs_con_chirho, lhs_args_chirho),
                    (con_chirho, args_chirho),
                ) =>
            {
                Some(problem_chirho)
            }
            TyEqLhsChirho::TefTyVarChirho {
                concrete_chirho, ..
            } if concrete_chirho.is_wanted_chirho() => Some(CheckTyEqResultChirho::CONCRETE_CHIRHO),
            _ => None,
        };
        let result_chirho = match problem_chirho {
            Some(problem_chirho) => Err(problem_chirho),
            None => self.recurse_into_family_chirho(flags_chirho, con_chirho, args_chirho),
        };
        match flags_chirho.tef_fam_app_chirho {
            TyEqFamAppChirho::TefaRecurseChirho => result_chirho,
            breaker_chirho => result_chirho
                .or_else(|_| self.break_fam_app_chirho(breaker_chirho, application_chirho)),
        }
    }

    /// `famAppBreaker`.
    fn break_fam_app_chirho(
        &mut self,
        breaker_chirho: TyEqFamAppChirho<'_>,
        application_chirho: TypeChirho,
    ) -> PuResultChirho {
        let kind_chirho = type_kind_chirho(application_chirho);
        let TyEqFamAppChirho::BreakWantedChirho(evidence_chirho, lhs_chirho) = breaker_chirho
        else {
            let new_chirho = self.tc_chirho.new_cycle_breaker_ty_var_chirho(kind_chirho);
            self.cycle_breakers_chirho
                .push((new_chirho, application_chirho));
            return Ok(ReductionChirho::refl_chirho(mk_ty_var_ty_chirho(
                new_chirho,
            )));
        };
        let level_chirho = lhs_chirho.level_chirho();
        let result_chirho = self.tc_chirho.check_promote_free_vars_chirho(
            CheckTyEqResultChirho::INSOLUBLE_OCCURS_CHIRHO,
            lhs_chirho,
            level_chirho,
            &ty_co_vars_of_type_chirho(kind_chirho),
        );
        if !result_chirho.is_ok_chirho() {
            return Err(result_chirho);
        }
        let new_chirho = match lhs_chirho.concrete_origin_chirho() {
            Some(origin_chirho) => self.tc_chirho.new_concrete_ty_var_ty_at_chirho(
                origin_chirho,
                level_chirho,
                kind_chirho,
            ),
            None => self
                .tc_chirho
                .new_meta_ty_var_ty_at_chirho(level_chirho, kind_chirho),
        };
        let loc_chirho = evidence_chirho.loc_chirho();
        let origin_chirho = CtOriginChirho::CycleBreakerOriginChirho(std::rc::Rc::clone(
            &loc_chirho.ctl_origin_chirho,
        ));
        let equality_chirho = self.tc_chirho.new_wanted_with_chirho(
            loc_chirho.with_origin_chirho(origin_chirho),
            evidence_chirho.rewriters_chirho(),
            mk_nom_eq_pred_chirho(application_chirho, new_chirho),
        );
        let co_chirho = equality_chirho.coercion_chirho();
        self.cts_chirho
            .push(CtChirho::CNonCanonicalChirho(equality_chirho));
        Ok(ReductionChirho::new_chirho(co_chirho, new_chirho))
    }

    /// `checkTyVar`.
    fn check_ty_var_chirho(
        &mut self,
        flags_chirho: &TyEqFlagsChirho<'_>,
        var_chirho: TyVarChirho,
    ) -> PuResultChirho {
        let TyEqLhsChirho::TefTyVarChirho {
            occurs_chirho,
            level_chirho,
            concrete_chirho,
        } = flags_chirho.tef_lhs_chirho
        else {
            return Ok(ReductionChirho::refl_chirho(mk_ty_var_ty_chirho(
                var_chirho,
            )));
        };
        // `promotionDone`: an earlier occurrence was promoted.
        let promoting_chirho = matches!(level_chirho, LevelCheckChirho::LcPromoteChirho { .. })
            || matches!(concrete_chirho, ConcreteCheckChirho::CcPromoteChirho(_));
        if promoting_chirho && var_chirho.solution_chirho().is_some() {
            return Ok(ReductionChirho::refl_chirho(mk_ty_var_ty_chirho(
                var_chirho,
            )));
        }
        let promotion_chirho = both_checks_chirho(
            both_checks_chirho(
                simple_occurs_check_chirho(occurs_chirho, var_chirho),
                ty_var_level_check_chirho(level_chirho, var_chirho),
            ),
            ty_var_concreteness_check_chirho(concrete_chirho, var_chirho),
        )?;
        let Some(promotion_chirho) = promotion_chirho else {
            return Ok(ReductionChirho::refl_chirho(mk_ty_var_ty_chirho(
                var_chirho,
            )));
        };
        let meta_chirho = var_chirho
            .meta_chirho()
            .expect("only meta variables are promoted");
        let kind_chirho = self.check_chirho(flags_chirho, var_chirho.kind_chirho())?;
        let info_chirho = promotion_chirho.origin_chirho.map_or(
            meta_chirho.mtv_info_chirho,
            MetaInfoChirho::ConcreteTvChirho,
        );
        let level_chirho = promotion_chirho
            .level_chirho
            .map_or(meta_chirho.mtv_tclvl_chirho, |level_chirho| {
                level_chirho.min_chirho(meta_chirho.mtv_tclvl_chirho)
            });
        let var_chirho = var_chirho.set_kind_chirho(kind_chirho.rd_type_chirho);
        Ok(ReductionChirho::new_chirho(
            kind_chirho.rd_co_chirho,
            self.tc_chirho
                .promote_meta_ty_var_chirho(info_chirho, level_chirho, var_chirho),
        ))
    }
}

/// `simpleOccursCheck`.
fn simple_occurs_check_chirho(
    occurs_chirho: Option<(TyVarChirho, CheckTyEqResultChirho)>,
    var_chirho: TyVarChirho,
) -> TyVarCheckChirho {
    match occurs_chirho {
        Some((lhs_chirho, problem_chirho))
            if lhs_chirho == var_chirho
                || occurs_in_chirho(lhs_chirho, var_chirho.kind_chirho()) =>
        {
            Err(problem_chirho)
        }
        _ => Ok(None),
    }
}

/// `tyVarLevelCheck`.
fn ty_var_level_check_chirho(
    check_chirho: LevelCheckChirho,
    var_chirho: TyVarChirho,
) -> TyVarCheckChirho {
    let (LevelCheckChirho::LcCheckChirho { level_chirho, .. }
    | LevelCheckChirho::LcPromoteChirho { level_chirho, .. }) = check_chirho
    else {
        return Ok(None);
    };
    if !var_chirho
        .level_chirho()
        .strictly_deeper_than_chirho(level_chirho)
    {
        return Ok(None);
    }
    match check_chirho {
        _ if var_chirho.is_skolem_ty_var_chirho() => {
            Err(CheckTyEqResultChirho::SKOLEM_ESCAPE_CHIRHO)
        }
        LevelCheckChirho::LcPromoteChirho { .. } => Ok(Some(PromotionChirho {
            level_chirho: Some(level_chirho),
            origin_chirho: None,
        })),
        LevelCheckChirho::LcCheckChirho {
            lenient_chirho: true,
            ..
        } => Ok(None),
        _ => Err(CheckTyEqResultChirho::SKOLEM_ESCAPE_CHIRHO),
    }
}

/// `tyVarConcretenessCheck`.
fn ty_var_concreteness_check_chirho(
    check_chirho: ConcreteCheckChirho,
    var_chirho: TyVarChirho,
) -> TyVarCheckChirho {
    match check_chirho {
        ConcreteCheckChirho::CcNoneChirho => Ok(None),
        _ if var_chirho.is_concrete_ty_var_chirho() => Ok(None),
        _ if !var_chirho.is_meta_ty_var_chirho() => Err(CheckTyEqResultChirho::CONCRETE_CHIRHO),
        ConcreteCheckChirho::CcCheckChirho => Ok(None),
        ConcreteCheckChirho::CcPromoteChirho(origin_chirho) => Ok(Some(PromotionChirho {
            level_chirho: None,
            origin_chirho: Some(origin_chirho),
        })),
    }
}

impl TcMChirho<'_> {
    /// `checkPromoteFreeVars`: promotes the variables to the level where it can.
    pub fn check_promote_free_vars_chirho(
        self,
        problem_chirho: CheckTyEqResultChirho,
        lhs_chirho: TyVarChirho,
        level_chirho: TcLevelChirho,
        vars_chirho: &TyVarSetChirho,
    ) -> CheckTyEqResultChirho {
        vars_chirho.iter_chirho().fold(
            CheckTyEqResultChirho::OK_CHIRHO,
            |result_chirho, var_chirho| {
                result_chirho.and_chirho(if var_chirho == lhs_chirho {
                    problem_chirho
                } else if !var_chirho
                    .level_chirho()
                    .strictly_deeper_than_chirho(level_chirho)
                {
                    CheckTyEqResultChirho::OK_CHIRHO
                } else if var_chirho.is_meta_ty_var_chirho() {
                    self.promote_meta_ty_var_chirho(
                        MetaInfoChirho::TauTvChirho,
                        level_chirho,
                        var_chirho,
                    );
                    CheckTyEqResultChirho::OK_CHIRHO
                } else {
                    CheckTyEqResultChirho::SKOLEM_ESCAPE_CHIRHO
                })
            },
        )
    }

    /// `promote_meta_tyvar`.
    pub fn promote_meta_ty_var_chirho(
        self,
        info_chirho: MetaInfoChirho,
        level_chirho: TcLevelChirho,
        var_chirho: TyVarChirho,
    ) -> TypeChirho {
        if let Some(solution_chirho) = var_chirho.solution_chirho() {
            return solution_chirho;
        }
        let new_chirho = mk_ty_var_ty_chirho(self.clone_meta_ty_var_with_info_chirho(
            info_chirho,
            level_chirho,
            var_chirho,
        ));
        write_meta_ty_var_chirho(var_chirho, new_chirho);
        new_chirho
    }
}
