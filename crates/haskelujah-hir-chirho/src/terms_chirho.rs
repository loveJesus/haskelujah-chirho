// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

use std::fmt;

use haskelujah_span_chirho::SpanChirho;

use crate::{NameIdChirho, NameInfoChirho, UnitIdentityChirho};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ExprIdChirho(pub u32);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SurfaceTypeChirho {
    BoolChirho,
    OrderingChirho,
    CharChirho,
    IntegerChirho,
    IntChirho,
    IOChirho,
    DeclaredChirho(NameIdChirho),
    /// Retain every supplied argument until the checker validates kinds and saturation.
    SynonymChirho(NameIdChirho),
    VariableChirho(NameIdChirho),
    AppChirho(Box<Self>, Box<Self>),
    FunChirho(Box<Self>, Box<Self>),
    ListChirho(Box<Self>),
    TupleChirho(Vec<Self>),
    UnboxedTupleChirho(Vec<Self>),
}

#[derive(Debug, Clone)]
pub struct SurfacePredicateChirho {
    pub class_chirho: NameIdChirho,
    pub argument_chirho: NameIdChirho,
}

#[derive(Debug, Clone)]
pub struct SurfaceSignatureChirho {
    pub binders_chirho: Vec<NameIdChirho>,
    pub context_chirho: Vec<SurfacePredicateChirho>,
    pub body_chirho: SurfaceTypeChirho,
}

#[derive(Debug, Clone)]
pub struct ExprChirho {
    pub id_chirho: ExprIdChirho,
    pub kind_chirho: ExprKindChirho,
    pub span_chirho: SpanChirho,
}

#[derive(Debug, Clone)]
pub enum ExprKindChirho {
    /// Only a manifest-selected instance-method root may consume this body owner.
    DeclaredBodyChirho(NameIdChirho),
    VarChirho(NameIdChirho),
    CharChirho(char),
    /// Producer-retained, exact Integer token; never the legacy i64 compatibility value.
    IntegerChirho(String),
    StringChirho(String),
    AppChirho(Box<ExprChirho>, Box<ExprChirho>),
    LamChirho(Vec<NameIdChirho>, Box<ExprChirho>),
    LetChirho(Vec<BindingChirho>, Box<ExprChirho>),
    IfChirho(Box<ExprChirho>, Box<ExprChirho>, Box<ExprChirho>),
    AnnChirho(Box<ExprChirho>, SurfaceTypeChirho),
    ListChirho(Vec<ExprChirho>),
    TupleChirho(Vec<ExprChirho>),
    MatchChirho(Vec<ExprChirho>, Vec<MatchArmChirho>),
}

#[derive(Debug, Clone)]
pub struct PatternChirho {
    pub id_chirho: ExprIdChirho,
    pub kind_chirho: PatternKindChirho,
    pub span_chirho: SpanChirho,
}

#[derive(Debug, Clone)]
pub enum PatternKindChirho {
    VariableChirho(NameIdChirho),
    WildcardChirho,
    ConstructorChirho(NameIdChirho, Vec<PatternChirho>),
    TupleChirho(Vec<PatternChirho>),
    ListChirho(Vec<PatternChirho>),
    ConsChirho(Box<PatternChirho>, Box<PatternChirho>),
    CharChirho(char),
    /// A fresh name for the lazy input and its checked Boolean test.
    NumericChirho(NameIdChirho, Box<ExprChirho>),
    AsChirho(NameIdChirho, Box<PatternChirho>),
}

impl PatternChirho {
    /// Visit every pattern node without using the host stack. Used for dependency
    /// discovery and Core expansion accounting, both independent of row priority.
    pub fn walk_chirho(&self) -> impl Iterator<Item = &Self> {
        let mut rest_chirho = Vec::new();
        let mut next_chirho = Some(self);
        std::iter::from_fn(move || {
            let item_chirho = next_chirho.take().or_else(|| rest_chirho.pop())?;
            match &item_chirho.kind_chirho {
                PatternKindChirho::ConstructorChirho(_, children_chirho)
                | PatternKindChirho::TupleChirho(children_chirho)
                | PatternKindChirho::ListChirho(children_chirho) => {
                    rest_chirho.extend(children_chirho.iter().rev());
                }
                PatternKindChirho::ConsChirho(head_chirho, tail_chirho) => {
                    next_chirho = Some(head_chirho);
                    rest_chirho.push(tail_chirho.as_ref());
                }
                PatternKindChirho::AsChirho(_, inner_chirho) => next_chirho = Some(inner_chirho),
                PatternKindChirho::VariableChirho(_)
                | PatternKindChirho::CharChirho(_)
                | PatternKindChirho::NumericChirho(..)
                | PatternKindChirho::WildcardChirho => {}
            }
            Some(item_chirho)
        })
    }
}

#[derive(Debug, Clone)]
pub struct MatchArmChirho {
    pub patterns_chirho: Vec<PatternChirho>,
    pub body_chirho: ExprChirho,
}

#[derive(Debug, Clone)]
pub struct DataDeclChirho {
    pub name_chirho: NameIdChirho,
    pub parameters_chirho: Vec<NameIdChirho>,
    pub constructors_chirho: Vec<ConstructorChirho>,
    /// Complete source constructors are present but deliberately unavailable.
    pub withheld_constructors_chirho: Vec<crate::OriginalNameChirho>,
}

#[derive(Debug, Clone)]
pub struct SynonymDeclChirho {
    pub name_chirho: NameIdChirho,
    pub parameters_chirho: Vec<NameIdChirho>,
    pub body_chirho: SurfaceTypeChirho,
    /// The first-order checker must decline, not refute, unimplemented PolyKinds uses.
    pub higher_kinds_partial_chirho: bool,
}

#[derive(Debug, Clone)]
pub struct ConstructorChirho {
    pub name_chirho: NameIdChirho,
    pub fields_chirho: Vec<SurfaceTypeChirho>,
    pub span_chirho: SpanChirho,
}

#[derive(Debug, Clone)]
pub struct BindingChirho {
    pub name_chirho: NameIdChirho,
    pub body_chirho: ExprChirho,
    pub signature_chirho: Option<SurfaceSignatureChirho>,
    pub restricted_chirho: bool,
    pub span_chirho: SpanChirho,
}

#[derive(Debug, Clone)]
pub struct ClassDeclChirho {
    /// PolyKinds editions decline unresolved parameter kinds instead of defaulting them.
    pub higher_kinds_partial_chirho: bool,
    pub name_chirho: NameIdChirho,
    pub parameter_chirho: NameIdChirho,
    pub superclasses_chirho: Vec<SurfacePredicateChirho>,
    pub superclass_selectors_chirho: Vec<NameIdChirho>,
    pub methods_chirho: Vec<ClassMethodChirho>,
}

#[derive(Debug, Clone)]
pub struct ClassMethodChirho {
    pub binders_chirho: Vec<NameIdChirho>,
    pub name_chirho: NameIdChirho,
    /// Ordinary signed binding, selected only when the instance omits this method.
    pub default_chirho: Option<NameIdChirho>,
    pub ty_chirho: SurfaceTypeChirho,
    pub span_chirho: SpanChirho,
}

#[derive(Debug, Clone)]
pub struct InstanceDeclChirho {
    pub name_chirho: NameIdChirho,
    pub class_chirho: NameIdChirho,
    pub head_chirho: SurfaceTypeChirho,
    pub binders_chirho: Vec<NameIdChirho>,
    pub context_chirho: Vec<SurfacePredicateChirho>,
    pub methods_chirho: Vec<InstanceMethodChirho>,
    pub span_chirho: SpanChirho,
}

#[derive(Debug, Clone)]
pub struct InstanceMethodChirho {
    pub method_chirho: NameIdChirho,
    pub binding_chirho: BindingChirho,
}

#[derive(Debug)]
pub struct PrimitiveBindingChirho {
    pub name_chirho: NameIdChirho,
    pub signature_chirho: SurfaceSignatureChirho,
    pub contract_chirho: PrimitiveContractChirho,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrimitiveContractChirho {
    pub kinds_chirho: Vec<crate::InterfaceTypeChirho>,
    pub ty_chirho: crate::InterfaceTypeChirho,
    pub arity_chirho: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct DeclaredBodyKeyChirho {
    pub unit_chirho: UnitIdentityChirho,
    pub module_chirho: String,
    pub class_chirho: crate::OriginalNameChirho,
    pub head_chirho: crate::WiredNameChirho,
    pub method_chirho: crate::OriginalNameChirho,
}

#[derive(Debug, Clone)]
pub struct DeclaredBodyChirho {
    pub key_chirho: DeclaredBodyKeyChirho,
    pub contract_chirho: PrimitiveContractChirho,
}

#[derive(Debug)]
pub struct ModuleChirho {
    // A catalogue proves identities only. The provenance stays on the HIR
    // even if a caller takes the tree out of RenamedDeclarationsChirho.
    pub(crate) names_only_chirho: bool,
    pub ghc2021_chirho: bool,
    pub unit_chirho: UnitIdentityChirho,
    pub module_chirho: String,
    pub names_chirho: Vec<NameInfoChirho>,
    pub imports_chirho: Vec<crate::ImportedInterfaceChirho>,
    pub exports_chirho: Vec<NameIdChirho>,
    pub fixities_chirho:
        std::collections::BTreeMap<crate::OriginalNameChirho, crate::InterfaceFixityChirho>,
    pub completeness_chirho: crate::CompletenessChirho,
    pub sliced_units_chirho: std::collections::BTreeSet<UnitIdentityChirho>,
    pub data_chirho: Vec<DataDeclChirho>,
    pub synonyms_chirho: Vec<SynonymDeclChirho>,
    pub classes_chirho: Vec<ClassDeclChirho>,
    pub instances_chirho: Vec<InstanceDeclChirho>,
    pub bindings_chirho: Vec<BindingChirho>,
    pub primitive_bindings_chirho: Vec<PrimitiveBindingChirho>,
    pub declared_bodies_chirho: std::collections::BTreeMap<NameIdChirho, DeclaredBodyChirho>,
}

impl ModuleChirho {
    /// A catalogue does not establish orphan coverage or import evidence.
    pub fn dependencies_need_checking_chirho(&self) -> bool {
        self.names_only_chirho
    }
}

#[derive(Debug, Clone, Copy)]
pub struct LimitsChirho {
    pub nodes_chirho: usize,
    pub depth_chirho: usize,
}

impl Default for LimitsChirho {
    fn default() -> Self {
        Self {
            nodes_chirho: 1 << 20,
            depth_chirho: 256,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HirErrorKindChirho {
    InvalidChirho,
    UnsupportedChirho,
    ResourceChirho,
}

#[derive(Debug, Clone)]
pub struct HirErrorChirho {
    pub kind_chirho: HirErrorKindChirho,
    pub message_chirho: String,
    pub span_chirho: SpanChirho,
}

impl fmt::Display for HirErrorChirho {
    fn fmt(&self, formatter_chirho: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter_chirho, "{}", self.message_chirho)
    }
}

impl std::error::Error for HirErrorChirho {}
