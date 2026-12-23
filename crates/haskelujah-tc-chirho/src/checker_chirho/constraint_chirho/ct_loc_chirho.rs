// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Where a constraint comes from: `CtLoc` and `CtLocEnv` of `compiler/GHC/Tc/Types/CtLoc.hs`
//! and the stack of contexts of `compiler/GHC/Tc/Types/ErrCtxt.hs`.
//! workflow: next-pipeline-chirho/front-end-chirho/constraint-solver-chirho

use std::rc::Rc;

use haskelujah_span_chirho::SpanChirho;

use super::origin_chirho::{CtOriginChirho, ExpectedFunTyOriginChirho, TypeOrKindChirho};
use crate::checker_chirho::things_chirho::{TyConBinderChirho, TyConFlavourChirho};
use crate::checker_chirho::types_chirho::{
    PredTypeChirho, SkolemInfoAnonChirho, TcLevelChirho, TypeChirho, UserTypeCtxtChirho,
};
use haskelujah_syntax_chirho::hs_chirho::NameChirho;

/// `ErrCtxtMsg`: one line of what the checker was doing. The constructors that show a piece
/// of the program belong to the code that walks it.
#[derive(Clone, Debug)]
pub enum ErrCtxtMsgChirho {
    ThetaCtxtChirho(UserTypeCtxtChirho, Vec<PredTypeChirho>),
    QuantifiedCtCtxtChirho(PredTypeChirho),
    InferredTypeCtxtChirho(NameChirho, TypeChirho),
    MethSigCtxtChirho(NameChirho, TypeChirho, TypeChirho),
    PatSigErrCtxtChirho(TypeChirho, TypeChirho),
    TyConDeclCtxtChirho(NameChirho, TyConFlavourChirho),
    AmbiguityCheckCtxtChirho(UserTypeCtxtChirho, bool),
    SubTypeCtxtChirho(TypeChirho, TypeChirho),
    /// `FunTysCtxt`: who applies or defines the function, its type, and to how many visible
    /// arguments.
    FunTysCtxtChirho(ExpectedFunTyOriginChirho, TypeChirho, usize),
    DerivInstCtxtChirho(PredTypeChirho),
    /// A piece of the program.
    SyntaxCtxtChirho(SpanChirho),
}

/// `[ErrCtxt]`: the contexts, the innermost first. Scopes share the outer ones.
#[derive(Clone, Debug, Default)]
pub struct ErrCtxtsChirho(Option<Rc<ErrCtxtNodeChirho>>);

#[derive(Debug)]
struct ErrCtxtNodeChirho {
    /// A landmark is always shown, however many there are.
    landmark_chirho: bool,
    message_chirho: ErrCtxtMsgChirho,
    outer_chirho: ErrCtxtsChirho,
}

impl ErrCtxtsChirho {
    #[must_use]
    pub fn with_chirho(&self, landmark_chirho: bool, message_chirho: ErrCtxtMsgChirho) -> Self {
        Self(Some(Rc::new(ErrCtxtNodeChirho {
            landmark_chirho,
            message_chirho,
            outer_chirho: self.clone(),
        })))
    }

    /// `popErrCtxt`.
    #[must_use]
    pub fn outer_chirho(&self) -> Self {
        self.0.as_ref().map_or_else(Self::default, |node_chirho| {
            node_chirho.outer_chirho.clone()
        })
    }

    /// The contexts, the innermost first, and whether each is a landmark.
    pub fn iter_chirho(&self) -> impl Iterator<Item = (bool, &ErrCtxtMsgChirho)> {
        std::iter::successors(self.0.as_deref(), |node_chirho| {
            node_chirho.outer_chirho.0.as_deref()
        })
        .map(|node_chirho| (node_chirho.landmark_chirho, &node_chirho.message_chirho))
    }
}

/// `CtLocEnv`: the part of the local environment that constraints keep.
#[derive(Clone, Debug)]
pub struct CtLocEnvChirho {
    pub ctl_ctxt_chirho: ErrCtxtsChirho,
    pub ctl_loc_chirho: SpanChirho,
    pub ctl_tclvl_chirho: TcLevelChirho,
    pub ctl_in_gen_code_chirho: bool,
}

/// `CtLoc`.
#[derive(Clone, Debug)]
pub struct CtLocChirho {
    pub ctl_origin_chirho: Rc<CtOriginChirho>,
    pub ctl_env_chirho: CtLocEnvChirho,
    pub ctl_t_or_k_chirho: Option<TypeOrKindChirho>,
    /// `SubGoalDepth`: how many steps of solving led here.
    pub ctl_depth_chirho: u32,
}

impl CtLocChirho {
    /// `mkGivenLoc`.
    pub fn given_chirho(
        level_chirho: TcLevelChirho,
        info_chirho: &'static SkolemInfoAnonChirho,
        env_chirho: &CtLocEnvChirho,
    ) -> Self {
        Self {
            ctl_origin_chirho: Rc::new(CtOriginChirho::GivenOriginChirho(info_chirho)),
            ctl_env_chirho: CtLocEnvChirho {
                ctl_tclvl_chirho: level_chirho,
                ..env_chirho.clone()
            },
            ctl_t_or_k_chirho: None,
            ctl_depth_chirho: 0,
        }
    }

    /// `mkKindEqLoc`: the location of the equality of the kinds of two types.
    #[must_use]
    pub fn kind_eq_chirho(&self, left_chirho: TypeChirho, right_chirho: TypeChirho) -> Self {
        let outer_chirho = Rc::clone(&self.ctl_origin_chirho);
        Self {
            ctl_origin_chirho: Rc::new(CtOriginChirho::KindEqOriginChirho(
                left_chirho,
                right_chirho,
                outer_chirho,
                self.ctl_t_or_k_chirho,
            )),
            ctl_t_or_k_chirho: Some(TypeOrKindChirho::KindLevelChirho),
            ..self.clone()
        }
    }

    /// `adjustCtLocTyConBinder`: the location of an argument for the binder.
    #[must_use]
    pub fn ty_con_binder_chirho(&self, binder_chirho: TyConBinderChirho) -> Self {
        self.adjust_chirho(
            binder_chirho.flag_chirho.is_visible_chirho(),
            binder_chirho.flag_chirho.is_named_chirho(),
        )
    }

    /// `adjustCtLoc`.
    #[must_use]
    pub fn adjust_chirho(&self, visible_chirho: bool, kind_chirho: bool) -> Self {
        let mut adjusted_chirho = self.clone();
        if kind_chirho {
            adjusted_chirho.ctl_t_or_k_chirho = Some(TypeOrKindChirho::KindLevelChirho);
        }
        if !visible_chirho {
            adjusted_chirho.ctl_origin_chirho = self.ctl_origin_chirho.to_invisible_chirho();
        }
        adjusted_chirho
    }

    /// `toInvisibleLoc`.
    #[must_use]
    pub fn to_invisible_chirho(&self) -> Self {
        self.adjust_chirho(false, false)
    }

    /// `ctLocLevel`.
    pub fn level_chirho(&self) -> TcLevelChirho {
        self.ctl_env_chirho.ctl_tclvl_chirho
    }

    /// `ctLocSpan`.
    pub fn span_chirho(&self) -> SpanChirho {
        self.ctl_env_chirho.ctl_loc_chirho
    }

    /// `bumpCtLocDepth`.
    #[must_use]
    pub fn bump_depth_chirho(&self) -> Self {
        Self {
            ctl_depth_chirho: self.ctl_depth_chirho + 1,
            ..self.clone()
        }
    }

    /// `setCtLocOrigin`.
    #[must_use]
    pub fn with_origin_chirho(&self, origin_chirho: impl Into<Rc<CtOriginChirho>>) -> Self {
        Self {
            ctl_origin_chirho: origin_chirho.into(),
            ..self.clone()
        }
    }

    /// `isGivenLoc`.
    pub fn is_given_chirho(&self) -> bool {
        self.ctl_origin_chirho.is_given_chirho()
    }
}
