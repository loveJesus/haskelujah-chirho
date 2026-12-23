// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Single constraints and their evidence: `Ct`, `CtEvidence`, flavours and
//! `CheckTyEqResult` of `compiler/GHC/Tc/Types/Constraint.hs`.
//! workflow: next-pipeline-chirho/front-end-chirho/constraint-solver-chirho

use std::fmt;
use std::rc::Rc;

use haskelujah_syntax_chirho::hs_chirho::OccNameChirho;

use super::coercion_chirho::{CoercionChirho, CoercionHoleChirho, RewriterSetChirho};
use super::ct_loc_chirho::CtLocChirho;
use super::evidence_chirho::{EvExprChirho, EvTermChirho, EvVarChirho};
use super::origin_chirho::{CtOriginChirho, FixedRuntimeRepOriginChirho};
use crate::checker_chirho::things_chirho::{
    CanEqLhsChirho, ClassChirho, EqRelChirho, TyConKeyChirho, mk_class_pred_chirho,
    mk_eq_pred_chirho, pred_type_eq_rel_chirho,
};
use crate::checker_chirho::types_chirho::{
    PredTypeChirho, TyVarChirho, TypeChirho, is_ty_con_key_app_maybe_chirho, split_app_tys_chirho,
    split_ty_con_app_maybe_chirho, user_type_error_maybe_chirho,
};

/// `TcEvDest`: where a wanted's evidence goes.
#[derive(Clone, Copy, Debug)]
pub enum TcEvDestChirho {
    /// Every sort of constraint except an equality.
    EvVarDestChirho(EvVarChirho),
    /// An equality.
    HoleDestChirho(CoercionHoleChirho),
}

/// `GivenCtEvidence`.
#[derive(Clone, Debug)]
pub struct GivenCtChirho {
    pub ctev_pred_chirho: PredTypeChirho,
    pub ctev_evar_chirho: EvVarChirho,
    pub ctev_loc_chirho: CtLocChirho,
}

/// `WantedCtEvidence`.
#[derive(Clone, Debug)]
pub struct WantedCtChirho {
    pub ctev_pred_chirho: PredTypeChirho,
    pub ctev_dest_chirho: TcEvDestChirho,
    pub ctev_loc_chirho: CtLocChirho,
    /// The wanted equalities that took part in rewriting this one.
    pub ctev_rewriters_chirho: RewriterSetChirho,
}

impl WantedCtChirho {
    /// `wantedCtEvEvId`.
    pub fn ev_id_chirho(&self) -> EvVarChirho {
        match self.ctev_dest_chirho {
            TcEvDestChirho::EvVarDestChirho(var_chirho) => var_chirho,
            TcEvDestChirho::HoleDestChirho(hole_chirho) => hole_chirho.co_var_chirho(),
        }
    }
}

/// `CtFlavour`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CtFlavourChirho {
    GivenChirho,
    WantedChirho,
}

/// `CtFlavourRole`.
pub type CtFlavourRoleChirho = (CtFlavourChirho, EqRelChirho);

/// `CtEvidence`.
#[derive(Clone)]
pub enum CtEvidenceChirho {
    CtGivenChirho(GivenCtChirho),
    CtWantedChirho(WantedCtChirho),
}

impl CtEvidenceChirho {
    /// `ctEvPred`.
    pub fn pred_chirho(&self) -> PredTypeChirho {
        match self {
            Self::CtGivenChirho(given_chirho) => given_chirho.ctev_pred_chirho,
            Self::CtWantedChirho(wanted_chirho) => wanted_chirho.ctev_pred_chirho,
        }
    }

    /// `ctEvLoc`.
    pub fn loc_chirho(&self) -> &CtLocChirho {
        match self {
            Self::CtGivenChirho(given_chirho) => &given_chirho.ctev_loc_chirho,
            Self::CtWantedChirho(wanted_chirho) => &wanted_chirho.ctev_loc_chirho,
        }
    }

    /// `ctEvOrigin`.
    pub fn origin_chirho(&self) -> &Rc<CtOriginChirho> {
        &self.loc_chirho().ctl_origin_chirho
    }

    /// `ctEvEqRel`, `ctEvRewriteEqRel`.
    pub fn eq_rel_chirho(&self) -> EqRelChirho {
        pred_type_eq_rel_chirho(self.pred_chirho())
    }

    /// `ctEvRewriters`.
    pub fn rewriters_chirho(&self) -> RewriterSetChirho {
        match self {
            Self::CtGivenChirho(_) => RewriterSetChirho::default(),
            Self::CtWantedChirho(wanted_chirho) => wanted_chirho.ctev_rewriters_chirho.clone(),
        }
    }

    /// `ctEvEvId`.
    pub fn ev_id_chirho(&self) -> EvVarChirho {
        match self {
            Self::CtGivenChirho(given_chirho) => given_chirho.ctev_evar_chirho,
            Self::CtWantedChirho(wanted_chirho) => wanted_chirho.ev_id_chirho(),
        }
    }

    /// `ctEvUnique`.
    pub fn unique_chirho(&self) -> u32 {
        self.ev_id_chirho().unique_chirho()
    }

    /// `ctEvExpr`.
    pub fn expr_chirho(&self) -> EvExprChirho {
        match self {
            Self::CtWantedChirho(WantedCtChirho {
                ctev_dest_chirho: TcEvDestChirho::HoleDestChirho(_),
                ..
            }) => EvExprChirho::CoercionChirho(self.coercion_chirho()),
            _ => EvExprChirho::VarChirho(self.ev_id_chirho()),
        }
    }

    /// `ctEvTerm`.
    pub fn term_chirho(&self) -> EvTermChirho {
        self.expr_chirho().into()
    }

    /// `ctEvCoercion`: the evidence of an equality.
    pub fn coercion_chirho(&self) -> CoercionChirho {
        match self {
            Self::CtWantedChirho(WantedCtChirho {
                ctev_dest_chirho: TcEvDestChirho::HoleDestChirho(hole_chirho),
                ..
            }) => CoercionChirho::hole_chirho(*hole_chirho),
            _ => CoercionChirho::co_var_chirho(self.ev_id_chirho()),
        }
    }

    /// `setCtEvLoc`.
    #[must_use]
    pub fn with_loc_chirho(mut self, loc_chirho: CtLocChirho) -> Self {
        match &mut self {
            Self::CtGivenChirho(given_chirho) => given_chirho.ctev_loc_chirho = loc_chirho,
            Self::CtWantedChirho(wanted_chirho) => wanted_chirho.ctev_loc_chirho = loc_chirho,
        }
        self
    }

    /// `setCtEvPredType`: the same evidence for an equal type.
    #[must_use]
    pub fn with_pred_chirho(mut self, pred_chirho: PredTypeChirho) -> Self {
        match &mut self {
            Self::CtGivenChirho(given_chirho) => {
                given_chirho.ctev_pred_chirho = pred_chirho;
                given_chirho.ctev_evar_chirho =
                    given_chirho.ctev_evar_chirho.set_type_chirho(pred_chirho);
            }
            Self::CtWantedChirho(wanted_chirho) => {
                wanted_chirho.ctev_pred_chirho = pred_chirho;
                wanted_chirho.ctev_dest_chirho = match wanted_chirho.ctev_dest_chirho {
                    TcEvDestChirho::EvVarDestChirho(var_chirho) => {
                        TcEvDestChirho::EvVarDestChirho(var_chirho.set_type_chirho(pred_chirho))
                    }
                    TcEvDestChirho::HoleDestChirho(hole_chirho) => {
                        TcEvDestChirho::HoleDestChirho(hole_chirho.set_type_chirho(pred_chirho))
                    }
                };
            }
        }
        self
    }

    pub fn is_wanted_chirho(&self) -> bool {
        matches!(self, Self::CtWantedChirho(_))
    }

    pub fn is_given_chirho(&self) -> bool {
        matches!(self, Self::CtGivenChirho(_))
    }

    /// `ctEvFlavour`.
    pub fn flavour_chirho(&self) -> CtFlavourChirho {
        match self {
            Self::CtGivenChirho(_) => CtFlavourChirho::GivenChirho,
            Self::CtWantedChirho(_) => CtFlavourChirho::WantedChirho,
        }
    }

    /// `ctEvFlavourRole`.
    pub fn flavour_role_chirho(&self) -> CtFlavourRoleChirho {
        (self.flavour_chirho(), self.eq_rel_chirho())
    }

    /// `mkTcEqPredLikeEv`: an equality of the same role as this one.
    pub fn eq_pred_like_chirho(
        &self,
        left_chirho: TypeChirho,
        right_chirho: TypeChirho,
    ) -> PredTypeChirho {
        mk_eq_pred_chirho(self.eq_rel_chirho(), left_chirho, right_chirho)
    }
}

impl fmt::Debug for CtEvidenceChirho {
    fn fmt(&self, f_chirho: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CtGivenChirho(given_chirho) => write!(
                f_chirho,
                "[G] {:?} :: {:?}",
                given_chirho.ctev_evar_chirho, given_chirho.ctev_pred_chirho
            ),
            Self::CtWantedChirho(wanted_chirho) => {
                write!(
                    f_chirho,
                    "[W] {:?} :: {:?}",
                    wanted_chirho.ev_id_chirho(),
                    wanted_chirho.ctev_pred_chirho
                )?;
                if !wanted_chirho.ctev_rewriters_chirho.is_empty_chirho() {
                    write!(f_chirho, " {:?}", wanted_chirho.ctev_rewriters_chirho)?;
                }
                Ok(())
            }
        }
    }
}

/// `eqCanRewrite`.
pub fn eq_can_rewrite_chirho(rewriter_chirho: EqRelChirho, rewritten_chirho: EqRelChirho) -> bool {
    rewriter_chirho == EqRelChirho::NomEqChirho || rewritten_chirho == EqRelChirho::ReprEqChirho
}

/// `eqCanRewriteFR`.
pub fn eq_can_rewrite_fr_chirho(
    rewriter_chirho: CtFlavourRoleChirho,
    rewritten_chirho: CtFlavourRoleChirho,
) -> bool {
    match (rewriter_chirho, rewritten_chirho) {
        ((CtFlavourChirho::GivenChirho, left_chirho), (_, right_chirho)) => {
            eq_can_rewrite_chirho(left_chirho, right_chirho)
        }
        (
            (CtFlavourChirho::WantedChirho, EqRelChirho::NomEqChirho),
            (CtFlavourChirho::WantedChirho, EqRelChirho::ReprEqChirho),
        ) => false,
        (
            (CtFlavourChirho::WantedChirho, left_chirho),
            (CtFlavourChirho::WantedChirho, right_chirho),
        ) => eq_can_rewrite_chirho(left_chirho, right_chirho),
        ((CtFlavourChirho::WantedChirho, _), (CtFlavourChirho::GivenChirho, _)) => false,
    }
}

/// `ExpansionFuel`: how many more times the superclasses of a constraint are expanded.
pub type ExpansionFuelChirho = u32;

/// `DictCt`: a class constraint, its arguments rewritten.
#[derive(Clone, Debug)]
pub struct DictCtChirho {
    pub di_ev_chirho: CtEvidenceChirho,
    pub di_cls_chirho: ClassChirho,
    pub di_tys_chirho: &'static [TypeChirho],
    pub di_pend_sc_chirho: ExpansionFuelChirho,
}

impl DictCtChirho {
    /// `dictCtPred`.
    pub fn pred_chirho(&self) -> PredTypeChirho {
        mk_class_pred_chirho(self.di_cls_chirho, self.di_tys_chirho)
    }

    /// `dictCtFlavourRole`.
    pub fn flavour_role_chirho(&self) -> CtFlavourRoleChirho {
        (self.di_ev_chirho.flavour_chirho(), EqRelChirho::NomEqChirho)
    }
}

/// `EqCt`: an equality in the direction in which it rewrites.
#[derive(Clone, Debug)]
pub struct EqCtChirho {
    pub eq_ev_chirho: CtEvidenceChirho,
    pub eq_lhs_chirho: CanEqLhsChirho,
    pub eq_rhs_chirho: TypeChirho,
    pub eq_eq_rel_chirho: EqRelChirho,
}

impl EqCtChirho {
    /// `eqCtFlavourRole`.
    pub fn flavour_role_chirho(&self) -> CtFlavourRoleChirho {
        (self.eq_ev_chirho.flavour_chirho(), self.eq_eq_rel_chirho)
    }
}

/// `IrredCt`: a constraint that cannot be used or solved as it stands.
#[derive(Clone, Debug)]
pub struct IrredCtChirho {
    pub ir_ev_chirho: CtEvidenceChirho,
    pub ir_reason_chirho: CtIrredReasonChirho,
}

/// `QCInst`: a quantified constraint, used as an instance.
#[derive(Clone, Debug)]
pub struct QcInstChirho {
    pub qci_ev_chirho: CtEvidenceChirho,
    pub qci_tvs_chirho: Vec<TyVarChirho>,
    pub qci_theta_chirho: Vec<PredTypeChirho>,
    pub qci_body_chirho: PredTypeChirho,
    pub qci_pend_sc_chirho: ExpansionFuelChirho,
}

/// `Ct`.
#[derive(Clone)]
pub enum CtChirho {
    CDictCanChirho(DictCtChirho),
    CIrredCanChirho(IrredCtChirho),
    CEqCanChirho(EqCtChirho),
    CQuantCanChirho(QcInstChirho),
    CNonCanonicalChirho(CtEvidenceChirho),
}

impl CtChirho {
    /// `mkNonCanonical` of a given for each variable (`mkGivens`).
    pub fn givens_chirho(loc_chirho: &CtLocChirho, vars_chirho: &[EvVarChirho]) -> Vec<Self> {
        vars_chirho
            .iter()
            .map(|var_chirho| {
                Self::CNonCanonicalChirho(CtEvidenceChirho::CtGivenChirho(GivenCtChirho {
                    ctev_pred_chirho: var_chirho.type_chirho(),
                    ctev_evar_chirho: *var_chirho,
                    ctev_loc_chirho: loc_chirho.clone(),
                }))
            })
            .collect()
    }

    /// `mkIrredCt`.
    pub fn irred_chirho(
        ir_reason_chirho: CtIrredReasonChirho,
        ir_ev_chirho: CtEvidenceChirho,
    ) -> Self {
        Self::CIrredCanChirho(IrredCtChirho {
            ir_ev_chirho,
            ir_reason_chirho,
        })
    }

    /// `ctEvidence`.
    pub fn evidence_chirho(&self) -> &CtEvidenceChirho {
        match self {
            Self::CDictCanChirho(ct_chirho) => &ct_chirho.di_ev_chirho,
            Self::CIrredCanChirho(ct_chirho) => &ct_chirho.ir_ev_chirho,
            Self::CEqCanChirho(ct_chirho) => &ct_chirho.eq_ev_chirho,
            Self::CQuantCanChirho(ct_chirho) => &ct_chirho.qci_ev_chirho,
            Self::CNonCanonicalChirho(evidence_chirho) => evidence_chirho,
        }
    }

    pub fn into_evidence_chirho(self) -> CtEvidenceChirho {
        match self {
            Self::CDictCanChirho(ct_chirho) => ct_chirho.di_ev_chirho,
            Self::CIrredCanChirho(ct_chirho) => ct_chirho.ir_ev_chirho,
            Self::CEqCanChirho(ct_chirho) => ct_chirho.eq_ev_chirho,
            Self::CQuantCanChirho(ct_chirho) => ct_chirho.qci_ev_chirho,
            Self::CNonCanonicalChirho(evidence_chirho) => evidence_chirho,
        }
    }

    /// `updCtEvidence`.
    pub fn evidence_mut_chirho(&mut self) -> &mut CtEvidenceChirho {
        match self {
            Self::CDictCanChirho(ct_chirho) => &mut ct_chirho.di_ev_chirho,
            Self::CIrredCanChirho(ct_chirho) => &mut ct_chirho.ir_ev_chirho,
            Self::CEqCanChirho(ct_chirho) => &mut ct_chirho.eq_ev_chirho,
            Self::CQuantCanChirho(ct_chirho) => &mut ct_chirho.qci_ev_chirho,
            Self::CNonCanonicalChirho(evidence_chirho) => evidence_chirho,
        }
    }

    pub fn loc_chirho(&self) -> &CtLocChirho {
        self.evidence_chirho().loc_chirho()
    }

    pub fn origin_chirho(&self) -> &Rc<CtOriginChirho> {
        self.evidence_chirho().origin_chirho()
    }

    pub fn pred_chirho(&self) -> PredTypeChirho {
        self.evidence_chirho().pred_chirho()
    }

    pub fn is_given_chirho(&self) -> bool {
        self.evidence_chirho().is_given_chirho()
    }

    pub fn is_wanted_chirho(&self) -> bool {
        self.evidence_chirho().is_wanted_chirho()
    }

    /// `ctFlavourRole`.
    pub fn flavour_role_chirho(&self) -> CtFlavourRoleChirho {
        match self {
            Self::CDictCanChirho(ct_chirho) => ct_chirho.flavour_role_chirho(),
            Self::CEqCanChirho(ct_chirho) => ct_chirho.flavour_role_chirho(),
            _ => self.evidence_chirho().flavour_role_chirho(),
        }
    }

    /// `isPendingScDict`.
    pub fn is_pending_sc_dict_chirho(&self) -> bool {
        matches!(self, Self::CDictCanChirho(ct_chirho) if ct_chirho.di_pend_sc_chirho > 0)
    }

    /// `insolubleCt`.
    pub fn is_insoluble_chirho(&self) -> bool {
        matches!(self, Self::CIrredCanChirho(ct_chirho) if ct_chirho.is_insoluble_chirho())
    }

    /// `insolubleWantedCt`: a wanted that can never be solved, and is worth an error of its
    /// own.
    pub fn is_insoluble_wanted_chirho(&self) -> bool {
        let Self::CIrredCanChirho(ct_chirho) = self else {
            return false;
        };
        let CtEvidenceChirho::CtWantedChirho(wanted_chirho) = &ct_chirho.ir_ev_chirho else {
            return false;
        };
        ct_chirho.is_insoluble_chirho()
            && wanted_chirho.ctev_rewriters_chirho.is_empty_chirho()
            && !wanted_chirho.ctev_loc_chirho.is_given_chirho()
            && !wanted_chirho
                .ctev_loc_chirho
                .ctl_origin_chirho
                .is_wanted_wanted_fun_dep_chirho()
    }
}

impl fmt::Debug for CtChirho {
    fn fmt(&self, f_chirho: &mut fmt::Formatter<'_>) -> fmt::Result {
        let sort_chirho = match self {
            Self::CDictCanChirho(ct_chirho) if ct_chirho.di_pend_sc_chirho > 0 => "CDictCan(psc)",
            Self::CDictCanChirho(_) => "CDictCan",
            Self::CIrredCanChirho(ct_chirho) => {
                return write!(
                    f_chirho,
                    "{:?} (CIrredCan {:?})",
                    ct_chirho.ir_ev_chirho, ct_chirho.ir_reason_chirho
                );
            }
            Self::CEqCanChirho(_) => "CEqCan",
            Self::CQuantCanChirho(_) => "CQuantCan",
            Self::CNonCanonicalChirho(_) => "CNonCanonical",
        };
        write!(f_chirho, "{:?} ({sort_chirho})", self.evidence_chirho())
    }
}

impl IrredCtChirho {
    /// `insolubleIrredCt`.
    pub fn is_insoluble_chirho(&self) -> bool {
        self.ir_reason_chirho.is_insoluble_chirho()
            || is_top_level_user_type_error_chirho(self.ir_ev_chirho.pred_chirho())
    }
}

/// `CtIrredReason`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CtIrredReasonChirho {
    /// Neither a class nor an equality, such as `c a` for a variable `c`.
    IrredShapeReasonChirho,
    /// An equality that failed the check of `CheckTyEqResult`.
    NonCanonicalReasonChirho(CheckTyEqResultChirho),
    /// A representational equality that may be solved once more is known.
    ReprEqReasonChirho,
    ShapeMismatchReasonChirho,
    AbstractTyConReasonChirho,
    /// An equality whose sides are of kinds not known to be equal yet. It waits for the holes
    /// of their equality, which are among its rewriters; GHC casts one side instead.
    HeteroKindsReasonChirho,
}

impl CtIrredReasonChirho {
    /// `isInsolubleReason`.
    pub fn is_insoluble_chirho(self) -> bool {
        match self {
            Self::IrredShapeReasonChirho
            | Self::ReprEqReasonChirho
            | Self::HeteroKindsReasonChirho => false,
            Self::NonCanonicalReasonChirho(result_chirho) => result_chirho.is_insoluble_chirho(),
            Self::ShapeMismatchReasonChirho | Self::AbstractTyConReasonChirho => true,
        }
    }
}

/// `CheckTyEqResult`: what is wrong with an equality for a variable or a family, if anything.
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub struct CheckTyEqResultChirho(u8);

impl CheckTyEqResultChirho {
    /// `cteOK`.
    pub const OK_CHIRHO: Self = Self(0);
    /// `cteImpredicative`: a `forall` or `=>` where none may be.
    pub const IMPREDICATIVE_CHIRHO: Self = Self(1);
    /// `cteTypeFamily`.
    pub const TYPE_FAMILY_CHIRHO: Self = Self(2);
    /// `cteInsolubleOccurs`.
    pub const INSOLUBLE_OCCURS_CHIRHO: Self = Self(4);
    /// `cteSolubleOccurs`: under a type family, whose reduction may remove it.
    pub const SOLUBLE_OCCURS_CHIRHO: Self = Self(8);
    /// `cteConcrete`.
    pub const CONCRETE_CHIRHO: Self = Self(32);
    /// `cteSkolemEscape`.
    pub const SKOLEM_ESCAPE_CHIRHO: Self = Self(64);

    const OCCURS_CHIRHO: Self = Self(4 | 8);

    /// `cterHasNoProblem`.
    pub fn is_ok_chirho(self) -> bool {
        self == Self::OK_CHIRHO
    }

    /// `cterHasProblem`.
    pub fn has_chirho(self, problem_chirho: Self) -> bool {
        self.0 & problem_chirho.0 != 0
    }

    /// `cterHasOnlyProblems`.
    pub fn has_only_chirho(self, problems_chirho: Self) -> bool {
        self.0 & !problems_chirho.0 == 0
    }

    /// `cterRemoveProblem`.
    #[must_use]
    pub fn without_chirho(self, problem_chirho: Self) -> Self {
        Self(self.0 & !problem_chirho.0)
    }

    /// `cterHasOccursCheck`.
    pub fn has_occurs_check_chirho(self) -> bool {
        self.has_chirho(Self::OCCURS_CHIRHO)
    }

    /// `cterClearOccursCheck`.
    #[must_use]
    pub fn clear_occurs_check_chirho(self) -> Self {
        self.without_chirho(Self::OCCURS_CHIRHO)
    }

    /// `cterSetOccursCheckSoluble`.
    #[must_use]
    pub fn set_occurs_check_soluble_chirho(self) -> Self {
        if self.has_chirho(Self::INSOLUBLE_OCCURS_CHIRHO) {
            self.without_chirho(Self::INSOLUBLE_OCCURS_CHIRHO)
                .and_chirho(Self::SOLUBLE_OCCURS_CHIRHO)
        } else {
            self
        }
    }

    /// `cterFromKind`: of the problems of a kind only an occurrence counts.
    #[must_use]
    pub fn from_kind_chirho(self) -> Self {
        Self(self.0 & Self::OCCURS_CHIRHO.0)
    }

    /// `cterIsInsoluble`.
    pub fn is_insoluble_chirho(self) -> bool {
        self.has_chirho(Self::IMPREDICATIVE_CHIRHO)
            || self.has_chirho(Self::INSOLUBLE_OCCURS_CHIRHO)
    }

    /// `<>`.
    #[must_use]
    pub const fn and_chirho(self, other_chirho: Self) -> Self {
        Self(self.0 | other_chirho.0)
    }
}

impl fmt::Debug for CheckTyEqResultChirho {
    fn fmt(&self, f_chirho: &mut fmt::Formatter<'_>) -> fmt::Result {
        let names_chirho = [
            (Self::IMPREDICATIVE_CHIRHO, "cteImpredicative"),
            (Self::TYPE_FAMILY_CHIRHO, "cteTypeFamily"),
            (Self::INSOLUBLE_OCCURS_CHIRHO, "cteInsolubleOccurs"),
            (Self::SOLUBLE_OCCURS_CHIRHO, "cteSolubleOccurs"),
            (Self::CONCRETE_CHIRHO, "cteConcrete"),
            (Self::SKOLEM_ESCAPE_CHIRHO, "cteSkolemEscape"),
        ];
        f_chirho
            .debug_set()
            .entries(
                names_chirho
                    .iter()
                    .filter(|(problem_chirho, _)| self.has_chirho(*problem_chirho))
                    .map(|(_, name_chirho)| name_chirho),
            )
            .finish()
    }
}

/// `getUserTypeErrorMsg`: the message of a `TypeError` anywhere in the constraint.
pub fn get_user_type_error_msg_chirho(pred_chirho: PredTypeChirho) -> Option<TypeChirho> {
    user_type_error_maybe_chirho(pred_chirho).or_else(|| {
        let (head_chirho, arguments_chirho) = split_app_tys_chirho(pred_chirho);
        if arguments_chirho.is_empty() {
            let (_, parts_chirho) = split_ty_con_app_maybe_chirho(head_chirho)?;
            parts_chirho
                .iter()
                .find_map(|part_chirho| get_user_type_error_msg_chirho(*part_chirho))
        } else {
            get_user_type_error_msg_chirho(head_chirho).or_else(|| {
                arguments_chirho
                    .iter()
                    .find_map(|part_chirho| get_user_type_error_msg_chirho(*part_chirho))
            })
        }
    })
}

/// `isTopLevelUserTypeError`.
pub fn is_top_level_user_type_error_chirho(pred_chirho: PredTypeChirho) -> bool {
    user_type_error_maybe_chirho(pred_chirho).is_some()
        || is_unsatisfiable_ct_maybe_chirho(pred_chirho).is_some()
}

/// `containsUserTypeError`.
pub fn contains_user_type_error_chirho(pred_chirho: PredTypeChirho) -> bool {
    get_user_type_error_msg_chirho(pred_chirho).is_some()
        || is_unsatisfiable_ct_maybe_chirho(pred_chirho).is_some()
}

/// `isUnsatisfiableCt_maybe`: the message of `Unsatisfiable msg`.
pub fn is_unsatisfiable_ct_maybe_chirho(pred_chirho: PredTypeChirho) -> Option<TypeChirho> {
    match is_ty_con_key_app_maybe_chirho(TyConKeyChirho::UnsatisfiableKeyChirho, pred_chirho)? {
        [message_chirho] => Some(*message_chirho),
        _ => None,
    }
}

/// `Hole`: an underscore, or a name out of scope, that is reported with its type.
#[derive(Clone, Debug)]
pub struct HoleChirho {
    pub hole_sort_chirho: HoleSortChirho,
    pub hole_occ_chirho: OccNameChirho,
    pub hole_ty_chirho: TypeChirho,
    pub hole_loc_chirho: CtLocChirho,
}

/// `HoleSort`.
#[derive(Clone, Debug)]
pub enum HoleSortChirho {
    /// `HoleExprRef`: where the term that throws goes when the error is deferred.
    ExprHoleChirho(Rc<std::cell::RefCell<Option<EvTermChirho>>>),
    TypeHoleChirho,
    /// The extra-constraints wildcard of a partial signature.
    ConstraintHoleChirho,
}

impl HoleChirho {
    /// `isOutOfScopeHole`.
    pub fn is_out_of_scope_chirho(&self) -> bool {
        !self
            .hole_occ_chirho
            .text_chirho
            .text_chirho()
            .starts_with('_')
    }
}

/// `DelayedError`: an error that waits to be reported with the unsolved constraints.
#[derive(Clone, Debug)]
pub enum DelayedErrorChirho {
    DeHoleChirho(HoleChirho),
    /// `DE_NotConcrete`: a representation that is not known.
    DeNotConcreteChirho {
        nce_loc_chirho: CtLocChirho,
        nce_frr_origin_chirho: &'static FixedRuntimeRepOriginChirho,
    },
    /// `DE_Multiplicity`: a submultiplicity that had to be an equality.
    DeMultiplicityChirho(CoercionChirho, CtLocChirho),
}
