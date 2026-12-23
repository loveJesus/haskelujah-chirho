// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! What the checker reports: the constructors of GHC's `TcRnMessage`
//! (`compiler/GHC/Tc/Errors/Types.hs`) that the solver and what is under it can make, with
//! GHC's codes (`compiler/GHC/Types/Error/Codes.hs`). The words are ours.
//! workflow: next-pipeline-chirho/front-end-chirho/constraint-solver-chirho

use haskelujah_span_chirho::SpanChirho;
use haskelujah_syntax_chirho::hs_chirho::{NameChirho, WarningTxtChirho};

use crate::checker_chirho::constraint_chirho::{
    ErrCtxtsChirho, FixedRuntimeRepOriginChirho, WantedConstraintsChirho,
};
use crate::checker_chirho::error_chirho::{SolverReportChirho, UserGivenChirho};
use crate::checker_chirho::things_chirho::ClassChirho;
use crate::checker_chirho::types_chirho::{
    PredTypeChirho, SkolemInfoAnonChirho, TyVarChirho, TypeChirho,
};
use crate::rename_chirho::RnMessageChirho;

/// `TcRnMessage`.
#[derive(Clone, Debug)]
pub enum TcRnMessageChirho {
    /// `TcRnSolverDepthError`: the constraint, and how deep the solver went.
    SolverDepthErrorChirho(PredTypeChirho, u32),
    /// `TcRnSimplifierTooManyIterations`.
    SimplifierTooManyIterationsChirho(WantedConstraintsChirho),
    /// `TcRnTypeDoesNotHaveFixedRuntimeRep`.
    TypeDoesNotHaveFixedRuntimeRepChirho(&'static FixedRuntimeRepOriginChirho),
    /// `TcRnSkolemEscape`: the variables that escape, the one they escape into, and its type.
    SkolemEscapeChirho(Vec<TyVarChirho>, TyVarChirho, TypeChirho),
    /// `TcRnMonomorphicBindings`: names that the monomorphism restriction applies to.
    MonomorphicBindingsChirho(Vec<NameChirho>),
    /// `TcRnCannotDefaultKindVar`.
    CannotDefaultKindVarChirho(TyVarChirho, TypeChirho),
    /// `TcRnUninferrableTyVar`.
    UninferrableTyVarChirho(Vec<TyVarChirho>),
    /// `TcRnInvalidDefaultedTyVar`.
    InvalidDefaultedTyVarChirho(Vec<PredTypeChirho>, Vec<TyVarChirho>),
    /// `TcRnDefaultedExceptionContext`.
    DefaultedExceptionContextChirho(SpanChirho),
    /// `TcRnWarnDefaulting`: constraints, the variable, and the type chosen for it.
    WarnDefaultingChirho(Vec<PredTypeChirho>, Option<TyVarChirho>, TypeChirho),
    /// `TcRnHasFieldResolvedIncomplete`: the field and the constructors without it.
    HasFieldResolvedIncompleteChirho(NameChirho),
    /// `TcRnSolverReport`: a constraint that could not be solved.
    SolverReportChirho(Box<SolverReportChirho>),
    /// `TcRnRedundantConstraints`: constraints that a signature or an instance does not need.
    RedundantConstraintsChirho(Vec<PredTypeChirho>, &'static SkolemInfoAnonChirho),
    /// `TcRnInaccessibleCode`: the match whose equalities contradict, and how.
    InaccessibleCodeChirho(UserGivenChirho, Box<SolverReportChirho>),
    /// `TcRnBadlyLevelled`, for a variable that would have to be lifted into a quotation.
    BadlyLevelledChirho(NameChirho),
    /// `TcRnPragmaWarning`: an instance that was used has a deprecation.
    InstanceWarningChirho(ClassChirho, Vec<TypeChirho>, &'static WarningTxtChirho),
    /// Whatever the renamer reports.
    RenamerChirho(Box<RnMessageChirho>),
}

impl TcRnMessageChirho {
    /// The number GHC prints as `[GHC-nnnnn]`.
    pub fn code_chirho(&self) -> Option<u32> {
        Some(match self {
            Self::SolverDepthErrorChirho(..) => 40404,
            Self::SimplifierTooManyIterationsChirho(_) => 95822,
            Self::TypeDoesNotHaveFixedRuntimeRepChirho(_) => 18478,
            Self::SkolemEscapeChirho(..) => 71451,
            Self::MonomorphicBindingsChirho(_) => 55524,
            Self::CannotDefaultKindVarChirho(..) => 79924,
            Self::UninferrableTyVarChirho(_) => 16220,
            Self::InvalidDefaultedTyVarChirho(..) => 45625,
            Self::DefaultedExceptionContextChirho(_) => 46235,
            Self::WarnDefaultingChirho(..) => 18042,
            Self::HasFieldResolvedIncompleteChirho(_) => 86894,
            Self::SolverReportChirho(report_chirho) => report_chirho.code_chirho(),
            Self::RedundantConstraintsChirho(..) => 30606,
            Self::InaccessibleCodeChirho(..) => 40564,
            Self::BadlyLevelledChirho(_) => 28914,
            Self::InstanceWarningChirho(_, _, warning_chirho) => match warning_chirho {
                WarningTxtChirho::WarningTxtChirho { .. } => 63394,
                WarningTxtChirho::DeprecatedTxtChirho(_) => 68441,
            },
            Self::RenamerChirho(message_chirho) => message_chirho.code_chirho(),
        })
    }
}

/// One message, with its place and what the checker was doing there.
#[derive(Clone, Debug)]
pub struct TcMessageChirho {
    pub span_chirho: SpanChirho,
    pub ctxt_chirho: ErrCtxtsChirho,
    pub is_error_chirho: bool,
    pub diagnostic_chirho: TcRnMessageChirho,
}

/// `Messages`, in the order they were reported.
#[derive(Clone, Debug, Default)]
pub struct MessagesChirho(Vec<TcMessageChirho>);

impl MessagesChirho {
    pub fn push_chirho(&mut self, message_chirho: TcMessageChirho) {
        self.0.push(message_chirho);
    }

    pub fn append_chirho(&mut self, mut other_chirho: Self) {
        self.0.append(&mut other_chirho.0);
    }

    /// `errorsFound`.
    pub fn has_errors_chirho(&self) -> bool {
        self.0
            .iter()
            .any(|message_chirho| message_chirho.is_error_chirho)
    }

    pub fn iter_chirho(&self) -> impl Iterator<Item = &TcMessageChirho> {
        self.0.iter()
    }
}
