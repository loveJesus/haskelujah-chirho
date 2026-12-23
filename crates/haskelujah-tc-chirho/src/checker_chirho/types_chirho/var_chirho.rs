// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Type variables and what binds them: the type half of `compiler/GHC/Types/Var.hs`, and
//! the details of the checker's own variables from `compiler/GHC/Tc/Utils/TcType.hs`.
//!
//! A [`TyVarChirho`] is one pointer and equal by its unique. The same variable can be met
//! with two kinds (a kind that was substituted or solved in one place and not in another);
//! such variables are equal and have different data.
//!
//! GHC's coercion variables do not occur in types here (`DV-1` of the architecture).
//! workflow: next-pipeline-chirho/front-end-chirho/checker-things-chirho

use crate::checker_chirho::constraint_chirho::FixedRuntimeRepOriginChirho;
use std::cell::Cell;
use std::fmt;
use std::hash::{Hash, Hasher};

use haskelujah_syntax_chirho::hs_chirho::{NameChirho, SpecificityChirho};

use super::rep_chirho::{KindChirho, ScaledChirho, TypeChirho, intern_ty_var_chirho};
use super::skolem_info_chirho::SkolemInfoChirho;

pub struct TyVarDataChirho {
    pub var_name_chirho: NameChirho,
    pub ty_var_kind_chirho: KindChirho,
    /// `Some` for GHC's `TcTyVar`.
    pub tc_ty_var_details_chirho: Option<&'static TcTyVarDetailsChirho>,
}

#[derive(Clone, Copy)]
pub struct TyVarChirho(pub(super) &'static TyVarDataChirho);

impl TyVarChirho {
    /// `mkTyVar`.
    pub fn new_chirho(name_chirho: NameChirho, kind_chirho: KindChirho) -> Self {
        intern_ty_var_chirho(name_chirho, kind_chirho, None)
    }

    /// `mkTcTyVar`.
    pub fn new_tc_chirho(
        name_chirho: NameChirho,
        kind_chirho: KindChirho,
        details_chirho: &'static TcTyVarDetailsChirho,
    ) -> Self {
        intern_ty_var_chirho(name_chirho, kind_chirho, Some(details_chirho))
    }

    pub fn name_chirho(self) -> NameChirho {
        self.0.var_name_chirho
    }

    pub fn unique_chirho(self) -> u32 {
        self.0.var_name_chirho.unique_chirho()
    }

    /// `tyVarKind`.
    pub fn kind_chirho(self) -> KindChirho {
        self.0.ty_var_kind_chirho
    }

    /// `tcTyVarDetails`, with nothing for a plain variable, which GHC calls a skolem of
    /// the outermost level.
    pub fn details_chirho(self) -> Option<&'static TcTyVarDetailsChirho> {
        self.0.tc_ty_var_details_chirho
    }

    /// `setTyVarKind`.
    pub fn set_kind_chirho(self, kind_chirho: KindChirho) -> Self {
        if kind_chirho.same_chirho(self.kind_chirho()) {
            return self;
        }
        intern_ty_var_chirho(self.name_chirho(), kind_chirho, self.details_chirho())
    }

    /// `setVarName`, and `setVarUnique` with it.
    pub fn set_name_chirho(self, name_chirho: NameChirho) -> Self {
        intern_ty_var_chirho(name_chirho, self.kind_chirho(), self.details_chirho())
    }

    pub fn is_tc_ty_var_chirho(self) -> bool {
        self.details_chirho().is_some()
    }

    pub fn is_meta_ty_var_chirho(self) -> bool {
        self.meta_chirho().is_some()
    }

    /// `isSkolemTyVar`: anything that is not a meta variable.
    pub fn is_skolem_ty_var_chirho(self) -> bool {
        !self.is_meta_ty_var_chirho()
    }

    pub fn meta_chirho(self) -> Option<&'static MetaTvChirho> {
        match self.details_chirho() {
            Some(TcTyVarDetailsChirho::MetaTvChirho(meta_chirho)) => Some(meta_chirho),
            _ => None,
        }
    }

    /// `metaTyVarRef` read: what a filled meta variable stands for.
    pub fn solution_chirho(self) -> Option<TypeChirho> {
        match self.meta_chirho()?.mtv_ref_chirho.get() {
            MetaDetailsChirho::FlexiChirho => None,
            MetaDetailsChirho::IndirectChirho(type_chirho) => Some(type_chirho),
        }
    }

    /// `isOverlappableTyVar`.
    pub fn is_overlappable_ty_var_chirho(self) -> bool {
        matches!(
            self.details_chirho(),
            Some(TcTyVarDetailsChirho::SkolemTvChirho {
                overlappable_chirho: true,
                ..
            })
        )
    }

    /// `isConcreteTyVar`.
    pub fn is_concrete_ty_var_chirho(self) -> bool {
        self.concrete_origin_chirho().is_some()
    }

    /// `isConcreteTyVar_maybe`.
    pub fn concrete_origin_chirho(self) -> Option<&'static FixedRuntimeRepOriginChirho> {
        match self.meta_chirho()?.mtv_info_chirho {
            MetaInfoChirho::ConcreteTvChirho(origin_chirho) => Some(origin_chirho),
            _ => None,
        }
    }

    /// `isCycleBreakerTyVar`.
    pub fn is_cycle_breaker_ty_var_chirho(self) -> bool {
        self.meta_chirho().is_some_and(|meta_chirho| {
            matches!(
                meta_chirho.mtv_info_chirho,
                MetaInfoChirho::CycleBreakerTvChirho
            )
        })
    }

    /// `isQLInstTyVar`: one that quick look made and has not yet demoted.
    pub fn is_ql_inst_ty_var_chirho(self) -> bool {
        self.meta_chirho().is_some_and(|meta_chirho| {
            meta_chirho.mtv_tclvl_chirho == TcLevelChirho::QlInstVarChirho
        })
    }

    /// `isPromotableMetaTyVar`.
    pub fn is_promotable_meta_ty_var_chirho(self) -> bool {
        self.meta_chirho()
            .is_some_and(|meta_chirho| meta_chirho.mtv_info_chirho.is_touchable_chirho())
    }

    /// `isTouchableMetaTyVar`: whether it may be solved at the level.
    pub fn is_touchable_at_chirho(self, level_chirho: TcLevelChirho) -> bool {
        self.meta_chirho().is_some_and(|meta_chirho| {
            meta_chirho.mtv_info_chirho.is_touchable_chirho()
                && meta_chirho
                    .mtv_tclvl_chirho
                    .same_depth_as_chirho(level_chirho)
        })
    }

    /// `isTyVarTyVar`: a meta variable that stands only for another variable.
    pub fn is_ty_var_ty_var_chirho(self) -> bool {
        self.meta_chirho().is_some_and(|meta_chirho| {
            matches!(meta_chirho.mtv_info_chirho, MetaInfoChirho::TyVarTvChirho)
        })
    }

    /// `isRuntimeUnkSkol`.
    pub fn is_runtime_unk_chirho(self) -> bool {
        matches!(
            self.details_chirho(),
            Some(TcTyVarDetailsChirho::RuntimeUnkChirho)
        )
    }

    /// `tcTyVarLevel`.
    pub fn level_chirho(self) -> TcLevelChirho {
        match self.details_chirho() {
            Some(TcTyVarDetailsChirho::MetaTvChirho(meta_chirho)) => meta_chirho.mtv_tclvl_chirho,
            Some(TcTyVarDetailsChirho::SkolemTvChirho { level_chirho, .. }) => *level_chirho,
            Some(TcTyVarDetailsChirho::RuntimeUnkChirho) | None => TcLevelChirho::TOP_CHIRHO,
        }
    }
}

impl PartialEq for TyVarChirho {
    fn eq(&self, other_chirho: &Self) -> bool {
        self.unique_chirho() == other_chirho.unique_chirho()
    }
}

impl Eq for TyVarChirho {}

impl Hash for TyVarChirho {
    fn hash<H: Hasher>(&self, state_chirho: &mut H) {
        self.unique_chirho().hash(state_chirho);
    }
}

impl fmt::Debug for TyVarChirho {
    fn fmt(&self, f_chirho: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f_chirho, "{}_{}", self.name_chirho(), self.unique_chirho())?;
        match self.details_chirho() {
            Some(details_chirho) => write!(f_chirho, "[{details_chirho:?}]"),
            None => Ok(()),
        }
    }
}

/// `TcTyVarDetails`.
pub enum TcTyVarDetailsChirho {
    /// A variable nothing may be put for.
    SkolemTvChirho {
        info_chirho: SkolemInfoChirho,
        level_chirho: TcLevelChirho,
        /// An instance may match below it although an overlapping one could match too: it
        /// is bound in an instance declaration's head.
        overlappable_chirho: bool,
    },
    /// Stands for an unknown type while a program is stopped.
    RuntimeUnkChirho,
    MetaTvChirho(MetaTvChirho),
}

impl TcTyVarDetailsChirho {
    /// Details live as long as the variables that point to them, which is the process.
    pub fn leak_chirho(self) -> &'static Self {
        Box::leak(Box::new(self))
    }
}

/// `MetaTv`: a variable to be solved.
pub struct MetaTvChirho {
    pub mtv_info_chirho: MetaInfoChirho,
    pub mtv_ref_chirho: Cell<MetaDetailsChirho>,
    pub mtv_tclvl_chirho: TcLevelChirho,
}

#[derive(Clone, Copy)]
pub enum MetaDetailsChirho {
    FlexiChirho,
    IndirectChirho(TypeChirho),
}

/// `MetaInfo`.
#[derive(Clone, Copy, Debug)]
pub enum MetaInfoChirho {
    /// Stands for a type without foralls.
    TauTvChirho,
    /// Stands for a variable.
    TyVarTvChirho,
    RuntimeUnkTvChirho,
    CycleBreakerTvChirho,
    /// Stands for a concrete type, whose representation is known, for this reason
    /// (`ConcreteTvOrigin`).
    ConcreteTvChirho(&'static FixedRuntimeRepOriginChirho),
}

impl MetaInfoChirho {
    /// `isTouchableInfo`.
    pub fn is_touchable_chirho(self) -> bool {
        !matches!(self, Self::CycleBreakerTvChirho)
    }
}

impl fmt::Debug for TcTyVarDetailsChirho {
    fn fmt(&self, f_chirho: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SkolemTvChirho {
                level_chirho,
                overlappable_chirho,
                ..
            } => {
                let sort_chirho = if *overlappable_chirho { "ssk" } else { "sk" };
                write!(f_chirho, "{sort_chirho}:{level_chirho:?}")
            }
            Self::RuntimeUnkChirho => f_chirho.write_str("rt"),
            Self::MetaTvChirho(meta_chirho) => {
                let sort_chirho = match meta_chirho.mtv_info_chirho {
                    MetaInfoChirho::TauTvChirho => "tau",
                    MetaInfoChirho::TyVarTvChirho => "tyv",
                    MetaInfoChirho::RuntimeUnkTvChirho => "rutv",
                    MetaInfoChirho::CycleBreakerTvChirho => "cbv",
                    MetaInfoChirho::ConcreteTvChirho(_) => "conc",
                };
                write!(f_chirho, "{sort_chirho}:{:?}", meta_chirho.mtv_tclvl_chirho)
            }
        }
    }
}

/// `TcLevel`: how many implications a variable or constraint is under.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum TcLevelChirho {
    TcLevelChirho(u32),
    /// The level of the variables quick look instantiates, deeper than every other.
    QlInstVarChirho,
}

impl TcLevelChirho {
    /// `topTcLevel`.
    pub const TOP_CHIRHO: Self = Self::TcLevelChirho(0);

    pub fn max_chirho(self, other_chirho: Self) -> Self {
        match (self, other_chirho) {
            (Self::TcLevelChirho(left_chirho), Self::TcLevelChirho(right_chirho)) => {
                Self::TcLevelChirho(left_chirho.max(right_chirho))
            }
            _ => Self::QlInstVarChirho,
        }
    }

    pub fn min_chirho(self, other_chirho: Self) -> Self {
        match (self, other_chirho) {
            (Self::TcLevelChirho(left_chirho), Self::TcLevelChirho(right_chirho)) => {
                Self::TcLevelChirho(left_chirho.min(right_chirho))
            }
            (Self::QlInstVarChirho, level_chirho) | (level_chirho, Self::QlInstVarChirho) => {
                level_chirho
            }
        }
    }

    /// `isTopTcLevel`.
    pub fn is_top_chirho(self) -> bool {
        self == Self::TOP_CHIRHO
    }

    /// `pushTcLevel`.
    #[must_use]
    pub fn push_chirho(self) -> Self {
        match self {
            Self::TcLevelChirho(level_chirho) => Self::TcLevelChirho(level_chirho + 1),
            Self::QlInstVarChirho => Self::QlInstVarChirho,
        }
    }

    pub fn strictly_deeper_than_chirho(self, context_chirho: Self) -> bool {
        match (self, context_chirho) {
            (Self::TcLevelChirho(own_chirho), Self::TcLevelChirho(context_chirho)) => {
                own_chirho > context_chirho
            }
            (Self::QlInstVarChirho, Self::TcLevelChirho(_)) => true,
            (_, Self::QlInstVarChirho) => false,
        }
    }

    pub fn deeper_than_or_same_chirho(self, context_chirho: Self) -> bool {
        match (self, context_chirho) {
            (Self::TcLevelChirho(own_chirho), Self::TcLevelChirho(context_chirho)) => {
                own_chirho >= context_chirho
            }
            (Self::TcLevelChirho(_), Self::QlInstVarChirho) => false,
            (Self::QlInstVarChirho, _) => true,
        }
    }

    pub fn same_depth_as_chirho(self, other_chirho: Self) -> bool {
        self == other_chirho
    }
}

impl fmt::Debug for TcLevelChirho {
    fn fmt(&self, f_chirho: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TcLevelChirho(level_chirho) => level_chirho.fmt(f_chirho),
            Self::QlInstVarChirho => f_chirho.write_str("qliv"),
        }
    }
}

/// `ForAllTyFlag`: how the argument for a variable is given.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ForAllTyFlagChirho {
    InvisibleChirho(SpecificityChirho),
    RequiredChirho,
}

impl ForAllTyFlagChirho {
    /// `forall {a}.`
    pub const INFERRED_CHIRHO: Self = Self::InvisibleChirho(SpecificityChirho::InferredChirho);
    /// `forall a.`
    pub const SPECIFIED_CHIRHO: Self = Self::InvisibleChirho(SpecificityChirho::SpecifiedChirho);

    /// `isVisibleForAllTyFlag`.
    pub fn is_visible_chirho(self) -> bool {
        self == Self::RequiredChirho
    }

    /// `isInvisibleForAllTyFlag`.
    pub fn is_invisible_chirho(self) -> bool {
        !self.is_visible_chirho()
    }

    /// `eqForAllVis`: whether types that differ in this flag alone are equal.
    pub fn eq_vis_chirho(self, other_chirho: Self) -> bool {
        self.is_visible_chirho() == other_chirho.is_visible_chirho()
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum TypeOrConstraintChirho {
    TypeLikeChirho,
    ConstraintLikeChirho,
}

/// `FunTyFlag`: which arrow, by argument and result, each a type (`T`) or constraint (`C`).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum FunTyFlagChirho {
    /// `->`
    FtfTTChirho,
    /// `-=>`
    FtfTCChirho,
    /// `=>`
    FtfCTChirho,
    /// `==>`
    FtfCCChirho,
}

impl FunTyFlagChirho {
    /// `mkFunTyFlag`.
    pub fn new_chirho(
        argument_chirho: TypeOrConstraintChirho,
        result_chirho: TypeOrConstraintChirho,
    ) -> Self {
        use TypeOrConstraintChirho::{ConstraintLikeChirho, TypeLikeChirho};
        match (argument_chirho, result_chirho) {
            (TypeLikeChirho, TypeLikeChirho) => Self::FtfTTChirho,
            (TypeLikeChirho, ConstraintLikeChirho) => Self::FtfTCChirho,
            (ConstraintLikeChirho, TypeLikeChirho) => Self::FtfCTChirho,
            (ConstraintLikeChirho, ConstraintLikeChirho) => Self::FtfCCChirho,
        }
    }

    /// `visArg`.
    pub fn vis_arg_chirho(result_chirho: TypeOrConstraintChirho) -> Self {
        Self::new_chirho(TypeOrConstraintChirho::TypeLikeChirho, result_chirho)
    }

    /// `invisArg`.
    pub fn invis_arg_chirho(result_chirho: TypeOrConstraintChirho) -> Self {
        Self::new_chirho(TypeOrConstraintChirho::ConstraintLikeChirho, result_chirho)
    }

    /// `isVisibleFunArg`.
    pub fn is_visible_chirho(self) -> bool {
        self.argument_chirho() == TypeOrConstraintChirho::TypeLikeChirho
    }

    /// `isInvisibleFunArg`.
    pub fn is_invisible_chirho(self) -> bool {
        !self.is_visible_chirho()
    }

    /// `isFUNArg`: the arrow that has a multiplicity.
    pub fn is_fun_chirho(self) -> bool {
        self == Self::FtfTTChirho
    }

    /// `funTyFlagArgTypeOrConstraint`.
    pub fn argument_chirho(self) -> TypeOrConstraintChirho {
        match self {
            Self::FtfTTChirho | Self::FtfTCChirho => TypeOrConstraintChirho::TypeLikeChirho,
            Self::FtfCTChirho | Self::FtfCCChirho => TypeOrConstraintChirho::ConstraintLikeChirho,
        }
    }

    /// `funTyFlagResultTypeOrConstraint`.
    pub fn result_chirho(self) -> TypeOrConstraintChirho {
        match self {
            Self::FtfTTChirho | Self::FtfCTChirho => TypeOrConstraintChirho::TypeLikeChirho,
            Self::FtfTCChirho | Self::FtfCCChirho => TypeOrConstraintChirho::ConstraintLikeChirho,
        }
    }
}

/// `VarBndr`: a variable and how it is bound.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct VarBndrChirho<F> {
    pub var_chirho: TyVarChirho,
    pub flag_chirho: F,
}

pub type ForAllTyBinderChirho = VarBndrChirho<ForAllTyFlagChirho>;
/// `InvisTVBinder`.
pub type InvisTvBinderChirho = VarBndrChirho<SpecificityChirho>;
/// `ReqTVBinder`.
pub type ReqTvBinderChirho = VarBndrChirho<()>;

impl<F> VarBndrChirho<F> {
    pub fn new_chirho(var_chirho: TyVarChirho, flag_chirho: F) -> Self {
        Self {
            var_chirho,
            flag_chirho,
        }
    }

    /// `binderType`.
    pub fn kind_chirho(&self) -> KindChirho {
        self.var_chirho.kind_chirho()
    }
}

impl<F: Copy> VarBndrChirho<F> {
    /// The same binder of another variable.
    pub fn with_var_chirho(self, var_chirho: TyVarChirho) -> Self {
        Self { var_chirho, ..self }
    }
}

impl InvisTvBinderChirho {
    /// `tyVarSpecToBinder`.
    pub fn to_for_all_chirho(self) -> ForAllTyBinderChirho {
        VarBndrChirho::new_chirho(
            self.var_chirho,
            ForAllTyFlagChirho::InvisibleChirho(self.flag_chirho),
        )
    }
}

impl<F: fmt::Debug> fmt::Debug for VarBndrChirho<F> {
    fn fmt(&self, f_chirho: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f_chirho,
            "({:?} :: {:?}, {:?})",
            self.var_chirho,
            self.kind_chirho(),
            self.flag_chirho
        )
    }
}

/// `binderVars`.
pub fn binder_vars_chirho<F>(binders_chirho: &[VarBndrChirho<F>]) -> Vec<TyVarChirho> {
    binders_chirho
        .iter()
        .map(|binder_chirho| binder_chirho.var_chirho)
        .collect()
}

/// `mkForAllTyBinders`.
pub fn mk_for_all_ty_binders_chirho(
    flag_chirho: ForAllTyFlagChirho,
    vars_chirho: &[TyVarChirho],
) -> Vec<ForAllTyBinderChirho> {
    vars_chirho
        .iter()
        .map(|var_chirho| VarBndrChirho::new_chirho(*var_chirho, flag_chirho))
        .collect()
}

/// `tyVarSpecToBinders`.
pub fn ty_var_spec_to_binders_chirho(
    binders_chirho: &[InvisTvBinderChirho],
) -> Vec<ForAllTyBinderChirho> {
    binders_chirho
        .iter()
        .map(|binder_chirho| binder_chirho.to_for_all_chirho())
        .collect()
}

/// `PiTyBinder`: what a function type or a forall takes.
#[derive(Clone, Copy, Debug)]
pub enum PiTyBinderChirho {
    NamedChirho(ForAllTyBinderChirho),
    AnonChirho(ScaledChirho, FunTyFlagChirho),
}

impl PiTyBinderChirho {
    /// `isInvisiblePiTyBinder`.
    pub fn is_invisible_chirho(self) -> bool {
        match self {
            Self::NamedChirho(binder_chirho) => binder_chirho.flag_chirho.is_invisible_chirho(),
            Self::AnonChirho(_, flag_chirho) => flag_chirho.is_invisible_chirho(),
        }
    }

    /// `isVisiblePiTyBinder`.
    pub fn is_visible_chirho(self) -> bool {
        !self.is_invisible_chirho()
    }

    /// `isInferredPiTyBinder`.
    pub fn is_inferred_chirho(self) -> bool {
        matches!(self, Self::NamedChirho(binder_chirho)
            if binder_chirho.flag_chirho == ForAllTyFlagChirho::INFERRED_CHIRHO)
    }

    pub fn is_named_chirho(self) -> bool {
        matches!(self, Self::NamedChirho(_))
    }

    /// `piTyBinderType`: the kind of the variable, or the type of the argument.
    pub fn type_chirho(self) -> TypeChirho {
        match self {
            Self::NamedChirho(binder_chirho) => binder_chirho.kind_chirho(),
            Self::AnonChirho(argument_chirho, _) => argument_chirho.scaled_thing_chirho,
        }
    }

    /// `namedPiTyBinder_maybe`.
    pub fn named_chirho(self) -> Option<TyVarChirho> {
        match self {
            Self::NamedChirho(binder_chirho) => Some(binder_chirho.var_chirho),
            Self::AnonChirho(..) => None,
        }
    }

    /// `anonPiTyBinderType_maybe`.
    pub fn anon_chirho(self) -> Option<TypeChirho> {
        match self {
            Self::NamedChirho(_) => None,
            Self::AnonChirho(argument_chirho, _) => Some(argument_chirho.scaled_thing_chirho),
        }
    }
}
