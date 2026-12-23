// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! The errors about constraints: `TcSolverReportMsg` and what it is made of, of
//! `compiler/GHC/Tc/Errors/Types.hs`.
//! workflow: next-pipeline-chirho/front-end-chirho/constraint-solver-chirho

use std::rc::Rc;

use haskelujah_span_chirho::SpanChirho;

use crate::checker_chirho::constraint_chirho::{
    CtChirho, CtEvidenceChirho, CtFlavourChirho, CtIrredReasonChirho, CtLocChirho, CtOriginChirho,
    FixedRuntimeRepOriginChirho, HoleChirho, ImplicationChirho, TcEvDestChirho,
};
use crate::checker_chirho::environment_chirho::ClsInstChirho;
use crate::checker_chirho::things_chirho::{EqRelChirho, pred_type_eq_rel_chirho};
use crate::checker_chirho::types_chirho::{
    PredTypeChirho, SkolemInfoAnonChirho, TyVarChirho, TypeChirho,
};

/// `ErrorItem`: a constraint to report.
#[derive(Clone, Debug)]
pub struct ErrorItemChirho {
    pub ei_pred_chirho: PredTypeChirho,
    pub ei_evdest_chirho: Option<TcEvDestChirho>,
    pub ei_flavour_chirho: CtFlavourChirho,
    pub ei_loc_chirho: CtLocChirho,
    /// Why it is irreducible, if it is.
    pub ei_m_reason_chirho: Option<CtIrredReasonChirho>,
    /// It was rewritten with a wanted equality, which is the one to report.
    pub ei_suppress_chirho: bool,
}

impl ErrorItemChirho {
    /// `mkErrorItem`; `None` for a constraint that nobody has to satisfy.
    pub(super) fn new_chirho(ct_chirho: &CtChirho) -> Option<Self> {
        if ignores_chirho(ct_chirho) {
            return None;
        }
        let evidence_chirho = ct_chirho.evidence_chirho();
        Some(Self {
            ei_pred_chirho: ct_chirho.pred_chirho(),
            ei_evdest_chirho: match evidence_chirho {
                CtEvidenceChirho::CtWantedChirho(wanted_chirho) => {
                    Some(wanted_chirho.ctev_dest_chirho)
                }
                CtEvidenceChirho::CtGivenChirho(_) => None,
            },
            ei_flavour_chirho: evidence_chirho.flavour_chirho(),
            ei_loc_chirho: ct_chirho.loc_chirho().clone(),
            ei_m_reason_chirho: match ct_chirho {
                CtChirho::CIrredCanChirho(irred_chirho) => Some(irred_chirho.ir_reason_chirho),
                _ => None,
            },
            ei_suppress_chirho: !evidence_chirho.rewriters_chirho().is_empty_chirho(),
        })
    }

    /// `errorItemOrigin`.
    pub fn origin_chirho(&self) -> &Rc<CtOriginChirho> {
        &self.ei_loc_chirho.ctl_origin_chirho
    }

    /// `errorItemEqRel`.
    pub fn eq_rel_chirho(&self) -> EqRelChirho {
        pred_type_eq_rel_chirho(self.ei_pred_chirho)
    }
}

/// `ignoreConstraint`: the kinds of an associated family's patterns are checked elsewhere.
pub(super) fn ignores_chirho(ct_chirho: &CtChirho) -> bool {
    matches!(
        &**ct_chirho.origin_chirho(),
        CtOriginChirho::AssocFamPatOriginChirho
    )
}

/// What a message says of an implication around the constraint.
#[derive(Clone, Debug)]
pub struct UserGivenChirho {
    pub info_chirho: &'static SkolemInfoAnonChirho,
    pub theta_chirho: Vec<PredTypeChirho>,
    pub span_chirho: SpanChirho,
}

impl From<&ImplicationChirho> for UserGivenChirho {
    fn from(implication_chirho: &ImplicationChirho) -> Self {
        Self {
            info_chirho: implication_chirho.ic_info_chirho,
            theta_chirho: implication_chirho
                .ic_given_chirho
                .iter()
                .map(|given_chirho| given_chirho.type_chirho())
                .collect(),
            span_chirho: implication_chirho.ic_env_chirho.ctl_loc_chirho,
        }
    }
}

/// `FixedRuntimeRepErrorInfo`.
#[derive(Clone, Debug)]
pub struct FrrInfoChirho {
    pub frr_info_origin_chirho: &'static FixedRuntimeRepOriginChirho,
    /// The concrete variable, and the type that is not concrete.
    pub frr_info_not_concrete_chirho: Option<(TyVarChirho, TypeChirho)>,
    pub frr_info_other_origin_chirho: Option<Rc<CtOriginChirho>>,
}

/// `TcSolverReportMsg`. `ExpectingMoreArguments` is the business of those who check kinds.
#[derive(Clone, Debug)]
pub enum SolverReportChirho {
    /// The quantification, and its variables in the order they were written.
    BadTelescopeChirho(&'static SkolemInfoAnonChirho, Vec<TyVarChirho>),
    /// The message of a `TypeError`.
    UserTypeErrorChirho(TypeChirho),
    /// The message of an `Unsatisfiable`.
    UnsatisfiableErrorChirho(TypeChirho),
    /// A hole, or a variable that is not in scope.
    ReportHoleErrorChirho(HoleChirho),
    CannotUnifyVariableChirho(MismatchMsgChirho, CannotUnifyReasonChirho),
    MismatchChirho(MismatchMsgChirho),
    FixedRuntimeRepErrorChirho(Vec<FrrInfoChirho>),
    UnboundImplicitParamsChirho(Vec<ErrorItemChirho>),
    /// Also the instances that might match if more were known.
    CannotResolveInstanceChirho(ErrorItemChirho, Vec<ClsInstChirho>),
    /// Those that match, and those that might.
    OverlappingInstancesChirho(ErrorItemChirho, Vec<ClsInstChirho>, Vec<ClsInstChirho>),
    /// The one that matches, and those that it may not overlap in Safe Haskell.
    UnsafeOverlapChirho(ErrorItemChirho, ClsInstChirho, Vec<ClsInstChirho>),
    MultiplicityCoercionsNotSupportedChirho,
}

/// `MismatchMsg`.
#[derive(Clone, Debug)]
pub enum MismatchMsgChirho {
    /// Two types that differ, from a place that says no more about them.
    BasicMismatchChirho(ErrorItemChirho, TypeChirho, TypeChirho),
    /// Two types that differ, within an actual and an expected type.
    TypeEqMismatchChirho(ErrorItemChirho, TypeChirho, TypeChirho),
    /// The givens around, the constraints, and the two types of an equality.
    CouldNotDeduceChirho(
        Vec<UserGivenChirho>,
        Vec<ErrorItemChirho>,
        Option<(TypeChirho, TypeChirho)>,
    ),
}

/// `CannotUnifyVariableReason`.
#[derive(Clone, Debug)]
pub enum CannotUnifyReasonChirho {
    CannotUnifyWithPolytypeChirho(TyVarChirho, TypeChirho),
    OccursCheckChirho(TyVarChirho, TypeChirho),
    /// The implication that binds the skolems, and those that escape.
    SkolemEscapeChirho(UserGivenChirho, Vec<TyVarChirho>),
    DifferentTyVarsChirho(TyVarChirho, TypeChirho),
    RepresentationalEqChirho(TyVarChirho, TypeChirho),
}

impl SolverReportChirho {
    /// The number GHC prints as `[GHC-nnnnn]`.
    pub fn code_chirho(&self) -> u32 {
        match self {
            Self::BadTelescopeChirho(..) => 97739,
            Self::UserTypeErrorChirho(_) => 64725,
            Self::UnsatisfiableErrorChirho(_) => 22250,
            Self::ReportHoleErrorChirho(_) => 88464,
            Self::CannotUnifyVariableChirho(_, reason_chirho) => reason_chirho.code_chirho(),
            Self::MismatchChirho(mismatch_chirho) => mismatch_chirho.code_chirho(),
            Self::FixedRuntimeRepErrorChirho(_) => 55287,
            Self::UnboundImplicitParamsChirho(_) => 91416,
            Self::CannotResolveInstanceChirho(..) => 39999,
            Self::OverlappingInstancesChirho(..) => 43085,
            Self::UnsafeOverlapChirho(..) => 36705,
            Self::MultiplicityCoercionsNotSupportedChirho => 59840,
        }
    }
}

impl MismatchMsgChirho {
    fn code_chirho(&self) -> u32 {
        match self {
            Self::BasicMismatchChirho(..) => 18872,
            Self::TypeEqMismatchChirho(..) => 83865,
            Self::CouldNotDeduceChirho(..) => 5617,
        }
    }
}

impl CannotUnifyReasonChirho {
    fn code_chirho(&self) -> u32 {
        match self {
            Self::CannotUnifyWithPolytypeChirho(..) => 91028,
            Self::OccursCheckChirho(..) => 27958,
            Self::SkolemEscapeChirho(..) => 46956,
            Self::DifferentTyVarsChirho(..) => 25897,
            Self::RepresentationalEqChirho(..) => 10283,
        }
    }
}
