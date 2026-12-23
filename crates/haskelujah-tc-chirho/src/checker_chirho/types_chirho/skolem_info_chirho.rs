// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! What bound a skolem, and which signature a type was written in: `SkolemInfo` and
//! `UserTypeCtxt` from `compiler/GHC/Tc/Types/Origin.hs`. Error messages read them.
//! workflow: next-pipeline-chirho/front-end-chirho/checker-things-chirho

use std::cell::OnceCell;
use std::fmt;
use std::rc::Rc;

use haskelujah_span_chirho::SpanChirho;
use haskelujah_syntax_chirho::hs_chirho::{
    HsIPNameChirho, HsMatchContextChirho, NameChirho, SymbolChirho, new_unique_chirho,
};

use super::rep_chirho::TypeChirho;
use super::var_chirho::TyVarChirho;
use crate::checker_chirho::constraint_chirho::CtOriginChirho;
use crate::checker_chirho::things_chirho::{ConLikeChirho, TyConChirho, TyConFlavourChirho};

/// `UserTypeCtxt`: where a type in the program stands.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum UserTypeCtxtChirho {
    FunSigCtxtChirho(NameChirho, ReportRedundantConstraintsChirho),
    InfSigCtxtChirho(NameChirho),
    ExprSigCtxtChirho(ReportRedundantConstraintsChirho),
    KindSigCtxtChirho,
    StandaloneKindSigCtxtChirho(NameChirho),
    TypeAppCtxtChirho,
    ConArgCtxtChirho(NameChirho),
    TySynCtxtChirho(NameChirho),
    PatSynCtxtChirho(NameChirho),
    PatSigCtxtChirho,
    ForSigCtxtChirho(NameChirho),
    DefaultDeclCtxtChirho,
    /// `true` for `deriving instance`.
    InstDeclCtxtChirho(bool),
    SpecInstCtxtChirho,
    GenSigCtxtChirho,
    /// `true` for `:kind!`.
    GhciCtxtChirho(bool),
    ClassScCtxtChirho(NameChirho),
    SigmaCtxtChirho,
    DataTyCtxtChirho(NameChirho),
    DerivClauseCtxtChirho,
    TyVarBndrKindCtxtChirho(NameChirho),
    RuleBndrTypeCtxtChirho(NameChirho),
    DataKindCtxtChirho(NameChirho),
    TySynKindCtxtChirho(NameChirho),
    TyFamResKindCtxtChirho(NameChirho),
}

/// Whether a constraint of the signature that is not needed is worth a warning, and where.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ReportRedundantConstraintsChirho {
    NoRrcChirho,
    WantRrcChirho(SpanChirho),
}

/// `SkolemInfo`: the reason, shared by all the skolems it bound.
#[derive(Clone, Copy)]
pub struct SkolemInfoChirho(&'static SkolemInfoDataChirho);

struct SkolemInfoDataChirho {
    unique_chirho: u32,
    /// Empty only until the skolems are made that a signature's info lists.
    anon_chirho: OnceCell<SkolemInfoAnonChirho>,
}

impl SkolemInfoChirho {
    /// `mkSkolemInfo`.
    pub fn new_chirho(anon_chirho: SkolemInfoAnonChirho) -> Self {
        let info_chirho = Self::open_chirho();
        info_chirho.tell_chirho(anon_chirho);
        info_chirho
    }

    /// The info of skolems that it will mention itself; [`tell_chirho`](Self::tell_chirho) has to follow.
    pub fn open_chirho() -> Self {
        Self(Box::leak(Box::new(SkolemInfoDataChirho {
            unique_chirho: new_unique_chirho(),
            anon_chirho: OnceCell::new(),
        })))
    }

    /// What the info is, once.
    pub fn tell_chirho(self, anon_chirho: SkolemInfoAnonChirho) -> &'static SkolemInfoAnonChirho {
        self.0.anon_chirho.get_or_init(|| anon_chirho)
    }

    /// `getSkolemInfo`.
    ///
    /// # Panics
    /// Before it is told.
    pub fn anon_chirho(self) -> &'static SkolemInfoAnonChirho {
        self.0.anon_chirho.get().expect("the skolem info is told")
    }

    pub fn unique_chirho(self) -> u32 {
        self.0.unique_chirho
    }
}

impl PartialEq for SkolemInfoChirho {
    fn eq(&self, other_chirho: &Self) -> bool {
        self.unique_chirho() == other_chirho.unique_chirho()
    }
}

impl Eq for SkolemInfoChirho {}

impl fmt::Debug for SkolemInfoChirho {
    fn fmt(&self, f_chirho: &mut fmt::Formatter<'_>) -> fmt::Result {
        // The info may list the skolem that is being printed.
        write!(f_chirho, "info {}", self.unique_chirho())
    }
}

/// `SkolemInfoAnon`.
#[derive(Clone, Debug)]
pub enum SkolemInfoAnonChirho {
    /// A signature: where it stands, its type, and the names of its variables with the
    /// skolems made for them.
    SigSkolChirho(
        UserTypeCtxtChirho,
        TypeChirho,
        Vec<(NameChirho, TyVarChirho)>,
    ),
    SigTypeSkolChirho(UserTypeCtxtChirho),
    /// A `forall` written in the program, with its variables' names.
    ForAllSkolChirho(Vec<NameChirho>),
    DerivSkolChirho(TypeChirho),
    InstSkolChirho(ClsInstOrQcChirho, PatersonSizeChirho),
    /// A method and whether it is in an instance (`true` for a default method's).
    MethSkolChirho(NameChirho, bool),
    FamInstSkolChirho,
    PatSkolChirho(ConLikeChirho, HsMatchContextChirho<NameChirho>),
    IpSkolChirho(Vec<HsIPNameChirho>),
    RuleSkolChirho(SymbolChirho),
    SpecESkolChirho(NameChirho),
    InferSkolChirho(Vec<(NameChirho, TypeChirho)>),
    BracketSkolChirho,
    UnifyForAllSkolChirho(TypeChirho),
    TyConSkolChirho(TyConFlavourChirho, NameChirho),
    DataConSkolChirho(NameChirho),
    ReifySkolChirho,
    RuntimeUnkSkolChirho,
    ArrowReboundIfSkolChirho,
    UnkSkolChirho,
}

/// Whether givens come from an instance declaration or a quantified constraint.
#[derive(Clone, Debug)]
pub enum ClsInstOrQcChirho {
    IsClsInstChirho,
    /// The constraint and where it comes from.
    IsQcChirho(TypeChirho, Rc<CtOriginChirho>),
}

/// `PatersonSize` (`compiler/GHC/Tc/Utils/TcType.hs`): what the Paterson conditions compare.
#[derive(Clone, Debug)]
pub enum PatersonSizeChirho {
    /// It mentions a type family, which can be of any size.
    PsTyFamChirho(TyConChirho),
    PsVanillaChirho {
        /// Its free variables, each as often as it occurs.
        ps_tvs_chirho: Vec<TyVarChirho>,
        ps_size_chirho: usize,
    },
}
