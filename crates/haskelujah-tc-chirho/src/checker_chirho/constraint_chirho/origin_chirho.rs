// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Why a constraint exists: `CtOrigin` and `FixedRuntimeRepOrigin` of
//! `compiler/GHC/Tc/Types/Origin.hs`. Where GHC keeps a piece of renamed syntax only to show
//! it, ours keeps its place and, where the words count, how GHC prints it.
//! workflow: next-pipeline-chirho/front-end-chirho/constraint-solver-chirho

use std::cell::OnceCell;
use std::fmt;
use std::rc::Rc;

use haskelujah_span_chirho::SpanChirho;
use haskelujah_syntax_chirho::hs_chirho::{
    HsIPNameChirho, ModuleChirho, NameChirho, OccNameChirho, SymbolChirho,
};

use crate::checker_chirho::environment_chirho::ClsInstChirho;
use crate::checker_chirho::things_chirho::{DataConChirho, FieldLabelChirho, IdChirho};
use crate::checker_chirho::types_chirho::{
    ClsInstOrQcChirho, PredTypeChirho, SkolemInfoAnonChirho, TypeChirho, UserTypeCtxtChirho,
};

/// `TypeOrKind`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TypeOrKindChirho {
    TypeLevelChirho,
    KindLevelChirho,
}

/// `TypedThing`: what has the type that an equality is about.
#[derive(Clone, Copy, Debug)]
pub enum TypedThingChirho {
    /// A type or an expression of the program.
    SyntaxThingChirho(SpanChirho),
    TypeThingChirho(TypeChirho),
    NameThingChirho(NameChirho),
}

/// `CtOrigin`.
#[derive(Clone, Debug)]
pub enum CtOriginChirho {
    GivenOriginChirho(&'static SkolemInfoAnonChirho),
    /// A superclass of a given: how many steps up, and whether it may not solve a wanted
    /// (`Note [Solving superclass constraints]` in GHC.Tc.TyCl.Instance).
    GivenSCOriginChirho(&'static SkolemInfoAnonChirho, usize, bool),
    OccurrenceOfChirho(NameChirho),
    OccurrenceOfRecSelChirho(OccNameChirho),
    AppOriginChirho,
    SpecPragOriginChirho(UserTypeCtxtChirho),
    TypeEqOriginChirho {
        uo_actual_chirho: TypeChirho,
        uo_expected_chirho: TypeChirho,
        uo_thing_chirho: Option<TypedThingChirho>,
        uo_visible_chirho: bool,
    },
    KindEqOriginChirho(
        TypeChirho,
        TypeChirho,
        Rc<CtOriginChirho>,
        Option<TypeOrKindChirho>,
    ),
    IPOccOriginChirho(HsIPNameChirho),
    OverLabelOriginChirho(SymbolChirho),
    /// The literal as GHC prints it.
    LiteralOriginChirho(SymbolChirho),
    NegateOriginChirho,
    /// The sequence as GHC prints it.
    ArithSeqOriginChirho(SymbolChirho),
    AssocFamPatOriginChirho,
    SectionOriginChirho,
    GetFieldOriginChirho(SymbolChirho),
    TupleOriginChirho,
    ExprSigOriginChirho,
    PatSigOriginChirho,
    PatOriginChirho,
    /// The pattern synonym whose signature claims to provide the constraint.
    ProvCtxtOriginChirho(NameChirho),
    RecordUpdOriginChirho,
    ViewPatOriginChirho,
    /// The superclasses of an instance; `true` for a naked one (`NakedSc`).
    ScOriginChirho(ClsInstOrQcChirho, bool),
    /// `true` for `deriving instance`, here and in the next two.
    DerivOriginChirho(bool),
    DerivOriginDCChirho(DataConChirho, usize, bool),
    DerivOriginCoerceChirho(IdChirho, TypeChirho, TypeChirho, bool),
    DefaultOriginChirho,
    DoOriginChirho,
    DoPatOriginChirho(SpanChirho),
    MCompOriginChirho,
    MCompPatOriginChirho(SpanChirho),
    ProcOriginChirho,
    ArrowCmdOriginChirho,
    AnnOriginChirho,
    /// Two constraints with a functional dependency between them.
    FunDepOrigin1Chirho(Box<[InteractingCtChirho; 2]>),
    /// A constraint and an instance declaration, with its place.
    FunDepOrigin2Chirho(
        PredTypeChirho,
        Rc<CtOriginChirho>,
        PredTypeChirho,
        SpanChirho,
    ),
    /// Two equalities of an injective family.
    InjTFOrigin1Chirho(Box<[InteractingCtChirho; 2]>),
    ExprHoleOriginChirho(Option<OccNameChirho>),
    TypeHoleOriginChirho(OccNameChirho),
    PatCheckOriginChirho,
    ListOriginChirho,
    IfThenElseOriginChirho,
    BracketOriginChirho,
    StaticOriginChirho,
    ImpedanceMatchingChirho(IdChirho),
    ShouldntHappenOriginChirho(&'static str),
    InstProvidedOriginChirho(ModuleChirho, ClsInstChirho),
    NonLinearPatternOriginChirho(NonLinearPatternReasonChirho, SpanChirho),
    OmittedFieldOriginChirho(Option<FieldLabelChirho>),
    UsageEnvironmentOfChirho(NameChirho),
    CycleBreakerOriginChirho(Rc<CtOriginChirho>),
    FRROriginChirho(&'static FixedRuntimeRepOriginChirho),
    WantedSuperclassOriginChirho(PredTypeChirho, Rc<CtOriginChirho>),
    InstanceSigOriginChirho(NameChirho, TypeChirho, TypeChirho),
    AmbiguityCheckOriginChirho(UserTypeCtxtChirho),
    ImplicitLiftOriginChirho(NameChirho),
}

/// One of two constraints that a new equality came from.
#[derive(Clone, Debug)]
pub struct InteractingCtChirho {
    pub pred_chirho: PredTypeChirho,
    pub origin_chirho: Rc<CtOriginChirho>,
    pub span_chirho: SpanChirho,
}

/// `NonLinearPatternReason`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum NonLinearPatternReasonChirho {
    LazyPatternReasonChirho,
    GeneralisedPatternReasonChirho,
    PatternSynonymReasonChirho,
    ViewPatternReasonChirho,
    OtherPatternReasonChirho,
}

impl CtOriginChirho {
    /// `isVisibleOrigin`.
    pub fn is_visible_chirho(&self) -> bool {
        match self {
            Self::TypeEqOriginChirho {
                uo_visible_chirho, ..
            } => *uo_visible_chirho,
            Self::KindEqOriginChirho(_, _, sub_chirho, _) => sub_chirho.is_visible_chirho(),
            _ => true,
        }
    }

    /// `toInvisibleOrigin`.
    pub fn to_invisible_chirho(self: &Rc<Self>) -> Rc<Self> {
        match &**self {
            Self::TypeEqOriginChirho {
                uo_actual_chirho,
                uo_expected_chirho,
                uo_thing_chirho,
                uo_visible_chirho: true,
            } => Rc::new(Self::TypeEqOriginChirho {
                uo_actual_chirho: *uo_actual_chirho,
                uo_expected_chirho: *uo_expected_chirho,
                uo_thing_chirho: *uo_thing_chirho,
                uo_visible_chirho: false,
            }),
            _ => Rc::clone(self),
        }
    }

    /// `isGivenOrigin`.
    pub fn is_given_chirho(&self) -> bool {
        match self {
            Self::GivenOriginChirho(_) | Self::GivenSCOriginChirho(..) => true,
            Self::CycleBreakerOriginChirho(origin_chirho) => origin_chirho.is_given_chirho(),
            _ => false,
        }
    }

    /// `isWantedWantedFunDepOrigin`.
    pub fn is_wanted_wanted_fun_dep_chirho(&self) -> bool {
        match self {
            Self::FunDepOrigin1Chirho(cts_chirho) | Self::InjTFOrigin1Chirho(cts_chirho) => {
                cts_chirho
                    .iter()
                    .all(|ct_chirho| !ct_chirho.origin_chirho.is_given_chirho())
            }
            _ => false,
        }
    }

    /// `isWantedSuperclassOrigin`.
    pub fn is_wanted_superclass_chirho(&self) -> bool {
        matches!(self, Self::WantedSuperclassOriginChirho(..))
    }

    /// `isPushCallStackOrigin_maybe`: what a call stack calls the call made here.
    pub fn push_call_stack_chirho(&self) -> Option<SymbolChirho> {
        match self {
            Self::GivenOriginChirho(_)
            | Self::GivenSCOriginChirho(..)
            | Self::IPOccOriginChirho(_) => None,
            Self::OccurrenceOfChirho(name_chirho) => Some(name_chirho.occ_chirho().text_chirho),
            _ => Some(SymbolChirho::new_chirho(&self.brief_chirho())),
        }
    }

    /// `pprCtOriginBriefly`. The words are GHC's, for a call stack shows them.
    pub fn brief_chirho(&self) -> String {
        let fixed_chirho = match self {
            Self::OccurrenceOfChirho(name_chirho) => {
                return format!("a use of {}", quoted_chirho(name_chirho.text_chirho()));
            }
            Self::OccurrenceOfRecSelChirho(occ_chirho)
            | Self::ExprHoleOriginChirho(Some(occ_chirho)) => {
                return format!(
                    "a use of {}",
                    quoted_chirho(occ_chirho.text_chirho.text_chirho())
                );
            }
            Self::IPOccOriginChirho(name_chirho) => {
                let text_chirho = format!("?{}", name_chirho.0.text_chirho());
                return format!(
                    "a use of implicit parameter {}",
                    quoted_chirho(&text_chirho)
                );
            }
            Self::OverLabelOriginChirho(label_chirho) => {
                let text_chirho = format!("#{}", label_chirho.text_chirho());
                return format!("the overloaded label {}", quoted_chirho(&text_chirho));
            }
            Self::LiteralOriginChirho(text_chirho) => {
                return format!("the literal {}", quoted_chirho(text_chirho.text_chirho()));
            }
            Self::ArithSeqOriginChirho(text_chirho) => {
                return format!(
                    "the arithmetic sequence {}",
                    quoted_chirho(text_chirho.text_chirho())
                );
            }
            Self::GetFieldOriginChirho(field_chirho) => {
                return format!(
                    "selecting the field {}",
                    quoted_chirho(field_chirho.text_chirho())
                );
            }
            Self::TypeHoleOriginChirho(occ_chirho) => {
                return format!(
                    "a use of wildcard {}",
                    quoted_chirho(occ_chirho.text_chirho.text_chirho())
                );
            }
            Self::UsageEnvironmentOfChirho(name_chirho) => {
                return format!(
                    "multiplicity of {}",
                    quoted_chirho(name_chirho.text_chirho())
                );
            }
            Self::OmittedFieldOriginChirho(Some(label_chirho)) => {
                return format!(
                    "omitted field {}",
                    quoted_chirho(label_chirho.fl_label_chirho().text_chirho())
                );
            }
            Self::ImplicitLiftOriginChirho(name_chirho) => {
                return format!(
                    "an implicit lift of {}",
                    quoted_chirho(name_chirho.text_chirho())
                );
            }
            Self::AppOriginChirho => "an application",
            Self::RecordUpdOriginChirho => "a record update",
            Self::ExprSigOriginChirho => "an expression type signature",
            Self::PatSigOriginChirho => "a pattern type signature",
            Self::PatOriginChirho => "a pattern",
            Self::ViewPatOriginChirho => "a view pattern",
            Self::SectionOriginChirho => "an operator section",
            Self::AssocFamPatOriginChirho => "the LHS of a family instance",
            Self::TupleOriginChirho => "a tuple",
            Self::NegateOriginChirho => "a use of syntactic negation",
            Self::ScOriginChirho(ClsInstOrQcChirho::IsClsInstChirho, _) => {
                "the superclasses of an instance declaration"
            }
            Self::ScOriginChirho(ClsInstOrQcChirho::IsQcChirho(..), _) => {
                "the head of a quantified constraint"
            }
            Self::DerivOriginChirho(true) => "a 'deriving' declaration",
            Self::DerivOriginChirho(false) => "the 'deriving' clause of a data type declaration",
            Self::DefaultOriginChirho => "a 'default' declaration",
            Self::DoOriginChirho | Self::DoPatOriginChirho(_) => "a do statement",
            Self::MCompOriginChirho => "a statement in a monad comprehension",
            Self::ProcOriginChirho => "a proc expression",
            Self::ArrowCmdOriginChirho => "an arrow command",
            Self::AnnOriginChirho => "an annotation",
            Self::ExprHoleOriginChirho(None) => "an expression hole",
            Self::PatCheckOriginChirho => "a pattern-match completeness check",
            Self::ListOriginChirho => "an overloaded list",
            Self::IfThenElseOriginChirho => "an if-then-else expression",
            Self::StaticOriginChirho => "a static form",
            Self::OmittedFieldOriginChirho(None) => "an omitted anonymous field",
            Self::BracketOriginChirho => "a quotation bracket",
            Self::GivenOriginChirho(_) => "a given constraint",
            Self::GivenSCOriginChirho(..) => "the superclass of a given constraint",
            Self::SpecPragOriginChirho(_) => "a SPECIALISE pragma",
            Self::FunDepOrigin1Chirho(_) | Self::FunDepOrigin2Chirho(..) => {
                "a functional dependency"
            }
            Self::InjTFOrigin1Chirho(_) => "an injective type family",
            Self::TypeEqOriginChirho { .. } => "a type equality",
            Self::KindEqOriginChirho(..) => "a kind equality",
            Self::DerivOriginDCChirho(..) => "a deriving clause",
            Self::DerivOriginCoerceChirho(method_chirho, ..) => {
                let method_chirho = quoted_chirho(method_chirho.name_chirho().text_chirho());
                return format!("the coercion of derived method {method_chirho}");
            }
            Self::MCompPatOriginChirho(_) => "a monad comprehension pattern",
            Self::ShouldntHappenOriginChirho(note_chirho) => {
                return (*note_chirho).to_owned();
            }
            Self::ProvCtxtOriginChirho(_) | Self::InstProvidedOriginChirho(..) => {
                "a provided constraint"
            }
            Self::CycleBreakerOriginChirho(origin_chirho) => return origin_chirho.brief_chirho(),
            Self::FRROriginChirho(_) => "a representation-polymorphism check",
            Self::WantedSuperclassOriginChirho(..) => "a superclass constraint",
            Self::InstanceSigOriginChirho(..) => "a type signature in an instance",
            Self::AmbiguityCheckOriginChirho(_) => "a type ambiguity check",
            Self::ImpedanceMatchingChirho(_) => "combining required constraints",
            Self::NonLinearPatternOriginChirho(..) => "a non-linear pattern",
        };
        fixed_chirho.to_owned()
    }
}

/// `quotes`, as GHC prints outside of a message: a name with a quote at either end stays bare.
fn quoted_chirho(text_chirho: &str) -> String {
    if text_chirho.starts_with('\'') || text_chirho.ends_with('\'') {
        text_chirho.to_owned()
    } else {
        format!("`{text_chirho}'")
    }
}

/// `FixedRuntimeRepOrigin`: what must have a representation known at compile time. Variables
/// that have to become concrete point to it, so it lives as long as they do.
#[derive(Clone)]
pub struct FixedRuntimeRepOriginChirho {
    /// Empty only until the type is made whose kind has the variable that points here.
    frr_type_chirho: OnceCell<TypeChirho>,
    pub frr_context_chirho: FixedRuntimeRepContextChirho,
}

impl FixedRuntimeRepOriginChirho {
    pub fn new_chirho(
        ty_chirho: TypeChirho,
        frr_context_chirho: FixedRuntimeRepContextChirho,
    ) -> &'static Self {
        let origin_chirho = Self::without_type_chirho(frr_context_chirho);
        origin_chirho.set_type_chirho(ty_chirho);
        origin_chirho
    }

    /// The reason for a variable in the kind of a type still to be made.
    pub fn without_type_chirho(frr_context_chirho: FixedRuntimeRepContextChirho) -> &'static Self {
        Box::leak(Box::new(Self {
            frr_type_chirho: OnceCell::new(),
            frr_context_chirho,
        }))
    }

    /// Tells the type, once.
    pub fn set_type_chirho(&self, ty_chirho: TypeChirho) {
        self.frr_type_chirho.get_or_init(|| ty_chirho);
    }

    /// # Panics
    /// Before the type is made.
    pub fn frr_type_chirho(&self) -> TypeChirho {
        *self.frr_type_chirho.get().expect("the type is made")
    }

    pub fn with_type_chirho(&self, ty_chirho: TypeChirho) -> &'static Self {
        Self::new_chirho(ty_chirho, self.frr_context_chirho)
    }
}

impl fmt::Debug for FixedRuntimeRepOriginChirho {
    fn fmt(&self, f_chirho: &mut fmt::Formatter<'_>) -> fmt::Result {
        // The type's kind may lead back here.
        write!(f_chirho, "{:?}", self.frr_context_chirho)
    }
}

/// `FixedRuntimeRepContext`.
#[derive(Clone, Copy, Debug)]
pub enum FixedRuntimeRepContextChirho {
    FRRRecordConChirho(OccNameChirho),
    FRRRecordUpdateChirho(NameChirho),
    FRRBinderChirho(NameChirho),
    FRRRepPolyIdChirho(NameChirho, RepPolyIdChirho, PositionChirho),
    FRRRepPolyUnliftedNewtypeChirho(DataConChirho),
    FRRPatBindChirho,
    FRRPatSynArgChirho,
    FRRCaseChirho,
    FRRDataConPatArgChirho(DataConChirho, usize),
    FRRUnboxedTupleChirho(usize),
    FRRUnboxedTupleSectionChirho(usize),
    FRRUnboxedSumChirho(Option<usize>),
    /// `true` for a monad comprehension, `false` for `do`.
    FRRBodyStmtChirho(bool, usize),
    FRRBodyStmtGuardChirho,
    FRRBindStmtChirho(bool),
    FRRBindStmtGuardChirho,
    FRRArrowChirho(FRRArrowContextChirho),
    FRRExpectedFunTyChirho(ExpectedFunTyOriginChirho, usize),
    FRRDeepSubsumptionChirho {
        frr_ds_expected_chirho: bool,
        frr_ds_position_chirho: PositionChirho,
    },
}

/// `RepPolyId`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RepPolyIdChirho {
    RepPolyPrimOpChirho,
    RepPolyTupleChirho,
    RepPolySumChirho,
    RepPolyFunctionChirho,
}

/// `Position`: the way from the top of a type to a part of it, the innermost step first.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PositionChirho {
    ArgumentChirho(&'static PositionChirho),
    ResultChirho(&'static PositionChirho),
    TopChirho,
}

impl PositionChirho {
    /// `Argument`.
    pub fn argument_chirho(self) -> Self {
        Self::ArgumentChirho(Box::leak(Box::new(self)))
    }

    /// `Result`.
    pub fn result_chirho(self) -> Self {
        Self::ResultChirho(Box::leak(Box::new(self)))
    }

    /// `mkArgPos`: the argument with this number, from 1, of the function at the innermost
    /// place.
    pub fn arg_pos_chirho(self, index_chirho: usize) -> Self {
        match self {
            Self::TopChirho => (1..index_chirho)
                .fold(Self::TopChirho, |position_chirho, _| {
                    position_chirho.result_chirho()
                })
                .argument_chirho(),
            Self::ResultChirho(rest_chirho) => {
                rest_chirho.arg_pos_chirho(index_chirho).result_chirho()
            }
            Self::ArgumentChirho(rest_chirho) => {
                rest_chirho.arg_pos_chirho(index_chirho).argument_chirho()
            }
        }
    }
}

/// `FRRArrowContext`: the commands and expressions of an arrow, by their places.
#[derive(Clone, Copy, Debug)]
pub enum FRRArrowContextChirho {
    ArrowCmdResTyChirho(SpanChirho),
    ArrowCmdAppChirho(SpanChirho, SpanChirho),
    ArrowCmdArrAppChirho(SpanChirho, SpanChirho),
    ArrowCmdCaseChirho,
    ArrowFunChirho(SpanChirho),
}

/// `ExpectedFunTyOrigin`: why a function type is expected.
#[derive(Clone, Copy, Debug)]
pub enum ExpectedFunTyOriginChirho {
    ExpectedFunTySyntaxOpChirho(SpanChirho),
    ExpectedFunTyViewPatChirho(SpanChirho),
    ExpectedFunTyArgChirho(TypedThingChirho, SpanChirho),
    /// The function and how many equations it has.
    ExpectedFunTyMatchesChirho(TypedThingChirho, usize),
    ExpectedFunTyLamChirho(SpanChirho),
}
