// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Expected types, which are checked against or inferred: `ExpType` from
//! `compiler/GHC/Tc/Utils/TcType.hs`, with the functions on it from
//! `compiler/GHC/Tc/Utils/TcMType.hs` of GHC 9.14.1.
//! workflow: next-pipeline-chirho/front-end-chirho/constraint-solver-chirho

use std::cell::Cell;
use std::rc::Rc;

use haskelujah_syntax_chirho::hs_chirho::new_unique_chirho;

use super::subsumption_chirho::DeepSubsumptionChirho;
use crate::checker_chirho::constraint_chirho::{
    CoercionChirho, FixedRuntimeRepContextChirho, FixedRuntimeRepOriginChirho,
};
use crate::checker_chirho::monad_chirho::{TcMChirho, TcResultChirho};
use crate::checker_chirho::things_chirho::{TyConKeyChirho, ty_con_ty_chirho};
use crate::checker_chirho::types_chirho::{
    ForAllTyBinderChirho, InvisTvBinderChirho, MultChirho, ScaledChirho, TcLevelChirho, TypeChirho,
    is_rho_ty_chirho, is_tau_ty_chirho, mk_type_app_chirho,
};

/// `ExpType`.
#[derive(Clone, Debug)]
pub enum ExpTypeChirho {
    CheckChirho(TypeChirho),
    InferChirho(Rc<InferResultChirho>),
}

/// `InferResult`: a hole for the type that is inferred.
#[derive(Debug)]
pub struct InferResultChirho {
    pub ir_uniq_chirho: u32,
    /// The type is promoted to this level.
    pub ir_lvl_chirho: TcLevelChirho,
    pub ir_frr_chirho: InferFrrFlagChirho,
    pub ir_inst_chirho: InferInstFlagChirho,
    pub ir_ref_chirho: Cell<Option<TypeChirho>>,
}

/// `InferFRRFlag`: whether the type's representation has to be known.
#[derive(Clone, Copy, Debug)]
pub enum InferFrrFlagChirho {
    IfrrCheckChirho(FixedRuntimeRepContextChirho),
    IfrrAnyChirho,
}

/// `InferInstFlag`: how far the type is instantiated before it goes into the hole.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum InferInstFlagChirho {
    IifSigmaChirho,
    IifShallowRhoChirho,
    IifDeepRhoChirho,
}

/// `ExpPatType`: what a pattern of a function's equation is matched against.
#[derive(Clone, Debug)]
pub enum ExpPatTypeChirho {
    ExpFunPatTyChirho(MultChirho, ExpTypeChirho),
    ExpForAllPatTyChirho(ForAllTyBinderChirho),
}

impl ExpPatTypeChirho {
    /// `mkCheckExpFunPatTy`.
    pub fn check_chirho(scaled_chirho: ScaledChirho) -> Self {
        Self::ExpFunPatTyChirho(
            scaled_chirho.scaled_mult_chirho,
            ExpTypeChirho::CheckChirho(scaled_chirho.scaled_thing_chirho),
        )
    }

    /// `mkInvisExpPatType`.
    pub fn invisible_chirho(binder_chirho: InvisTvBinderChirho) -> Self {
        Self::ExpForAllPatTyChirho(binder_chirho.to_for_all_chirho())
    }

    /// `isVisibleExpPatType`.
    pub fn is_visible_chirho(&self) -> bool {
        match self {
            Self::ExpFunPatTyChirho(..) => true,
            Self::ExpForAllPatTyChirho(binder_chirho) => {
                binder_chirho.flag_chirho.is_visible_chirho()
            }
        }
    }
}

impl InferResultChirho {
    pub fn new_chirho(
        level_chirho: TcLevelChirho,
        inst_chirho: InferInstFlagChirho,
        frr_chirho: InferFrrFlagChirho,
    ) -> Self {
        Self {
            ir_uniq_chirho: new_unique_chirho(),
            ir_lvl_chirho: level_chirho,
            ir_frr_chirho: frr_chirho,
            ir_inst_chirho: inst_chirho,
            ir_ref_chirho: Cell::new(None),
        }
    }
}

impl ExpTypeChirho {
    /// `checkingExpType_maybe`.
    pub fn checking_chirho(&self) -> Option<TypeChirho> {
        match self {
            Self::CheckChirho(ty_chirho) => Some(*ty_chirho),
            Self::InferChirho(_) => None,
        }
    }

    /// `readExpType_maybe`.
    pub fn read_maybe_chirho(&self) -> Option<TypeChirho> {
        match self {
            Self::CheckChirho(ty_chirho) => Some(*ty_chirho),
            Self::InferChirho(result_chirho) => result_chirho.ir_ref_chirho.get(),
        }
    }

    /// `readExpType`.
    ///
    /// # Panics
    /// When nothing is inferred yet.
    pub fn read_chirho(&self) -> TypeChirho {
        self.read_maybe_chirho()
            .expect("the expected type is inferred")
    }

    /// `isRhoExpTy`.
    pub fn is_rho_chirho(&self) -> bool {
        self.checking_chirho().is_none_or(is_rho_ty_chirho)
    }
}

impl TcMChirho<'_> {
    /// `newInferExpType`.
    pub fn new_infer_exp_type_chirho(self, inst_chirho: InferInstFlagChirho) -> ExpTypeChirho {
        ExpTypeChirho::InferChirho(Rc::new(InferResultChirho::new_chirho(
            self.level_chirho(),
            inst_chirho,
            InferFrrFlagChirho::IfrrAnyChirho,
        )))
    }

    /// `newInferExpTypeFRR`.
    pub fn new_infer_exp_type_frr_chirho(
        self,
        inst_chirho: InferInstFlagChirho,
        context_chirho: FixedRuntimeRepContextChirho,
    ) -> ExpTypeChirho {
        let frr_chirho = if self.lcl_chirho.tcl_typed_bracket_chirho {
            InferFrrFlagChirho::IfrrAnyChirho
        } else {
            InferFrrFlagChirho::IfrrCheckChirho(context_chirho)
        };
        ExpTypeChirho::InferChirho(Rc::new(InferResultChirho::new_chirho(
            self.level_chirho(),
            inst_chirho,
            frr_chirho,
        )))
    }

    /// `runInfer`: gives the type that the action inferred, too.
    fn run_infer_chirho<T>(
        self,
        expected_chirho: ExpTypeChirho,
        action_chirho: impl FnOnce(&ExpTypeChirho) -> TcResultChirho<T>,
    ) -> TcResultChirho<(T, TypeChirho)> {
        let result_chirho = action_chirho(&expected_chirho)?;
        Ok((result_chirho, expected_chirho.read_chirho()))
    }

    /// `runInferSigma`, `runInferKind`.
    pub fn run_infer_sigma_chirho<T>(
        self,
        action_chirho: impl FnOnce(&ExpTypeChirho) -> TcResultChirho<T>,
    ) -> TcResultChirho<(T, TypeChirho)> {
        self.run_infer_chirho(
            self.new_infer_exp_type_chirho(InferInstFlagChirho::IifSigmaChirho),
            action_chirho,
        )
    }

    /// `runInferRho`.
    pub fn run_infer_rho_chirho<T>(
        self,
        action_chirho: impl FnOnce(&ExpTypeChirho) -> TcResultChirho<T>,
    ) -> TcResultChirho<(T, TypeChirho)> {
        self.run_infer_chirho(
            self.new_infer_exp_type_chirho(InferInstFlagChirho::IifDeepRhoChirho),
            action_chirho,
        )
    }

    /// `runInferSigmaFRR`.
    pub fn run_infer_sigma_frr_chirho<T>(
        self,
        context_chirho: FixedRuntimeRepContextChirho,
        action_chirho: impl FnOnce(&ExpTypeChirho) -> TcResultChirho<T>,
    ) -> TcResultChirho<(T, TypeChirho)> {
        let expected_chirho =
            self.new_infer_exp_type_frr_chirho(InferInstFlagChirho::IifSigmaChirho, context_chirho);
        self.run_infer_chirho(expected_chirho, action_chirho)
    }

    /// `runInferRhoFRR`.
    pub fn run_infer_rho_frr_chirho<T>(
        self,
        context_chirho: FixedRuntimeRepContextChirho,
        action_chirho: impl FnOnce(&ExpTypeChirho) -> TcResultChirho<T>,
    ) -> TcResultChirho<(T, TypeChirho)> {
        let expected_chirho = self
            .new_infer_exp_type_frr_chirho(InferInstFlagChirho::IifDeepRhoChirho, context_chirho);
        self.run_infer_chirho(expected_chirho, action_chirho)
    }

    /// `expTypeToType`: an empty hole gets a variable.
    pub fn exp_type_to_type_chirho(self, expected_chirho: &ExpTypeChirho) -> TypeChirho {
        let result_chirho = match expected_chirho {
            ExpTypeChirho::CheckChirho(ty_chirho) => return *ty_chirho,
            ExpTypeChirho::InferChirho(result_chirho) => result_chirho,
        };
        if let Some(ty_chirho) = result_chirho.ir_ref_chirho.get() {
            self.ensure_mono_type_chirho(ty_chirho);
            return ty_chirho;
        }
        let rep_kind_chirho = ty_con_ty_chirho(TyConKeyChirho::RuntimeRepKeyChirho);
        let level_chirho = result_chirho.ir_lvl_chirho;
        let tau_chirho = match result_chirho.ir_frr_chirho {
            InferFrrFlagChirho::IfrrAnyChirho => {
                let rep_chirho = self.new_meta_ty_var_ty_at_chirho(level_chirho, rep_kind_chirho);
                self.new_meta_ty_var_ty_at_chirho(level_chirho, mk_type_app_chirho(rep_chirho))
            }
            InferFrrFlagChirho::IfrrCheckChirho(context_chirho) => {
                let origin_chirho =
                    FixedRuntimeRepOriginChirho::without_type_chirho(context_chirho);
                let rep_chirho = self.new_concrete_ty_var_ty_at_chirho(
                    origin_chirho,
                    level_chirho,
                    rep_kind_chirho,
                );
                let tau_chirho =
                    self.new_meta_ty_var_ty_at_chirho(level_chirho, mk_type_app_chirho(rep_chirho));
                origin_chirho.set_type_chirho(tau_chirho);
                tau_chirho
            }
        };
        result_chirho.ir_ref_chirho.set(Some(tau_chirho));
        tau_chirho
    }

    /// `ensureMonoType`: a type with a forall is unified with a variable, which is an error.
    pub fn ensure_mono_type_chirho(self, ty_chirho: TypeChirho) {
        if !is_tau_ty_chirho(ty_chirho) {
            self.unify_invisible_type_chirho(ty_chirho, self.new_open_flexi_ty_var_ty_chirho());
        }
    }

    /// `promoteTcType`: a type of the level that is equal to this one.
    pub fn promote_tc_type_chirho(
        self,
        level_chirho: TcLevelChirho,
        ty_chirho: TypeChirho,
    ) -> (CoercionChirho, TypeChirho) {
        if self.level_chirho().same_depth_as_chirho(level_chirho) {
            return (CoercionChirho::ReflChirho, ty_chirho);
        }
        let rep_chirho = self.new_meta_ty_var_ty_at_chirho(
            level_chirho,
            ty_con_ty_chirho(TyConKeyChirho::RuntimeRepKeyChirho),
        );
        let promoted_chirho =
            self.new_meta_ty_var_ty_at_chirho(level_chirho, mk_type_app_chirho(rep_chirho));
        (
            self.unify_invisible_type_chirho(ty_chirho, promoted_chirho),
            promoted_chirho,
        )
    }

    /// `getDeepSubsumptionFlag`.
    pub fn deep_subsumption_chirho(self) -> DeepSubsumptionChirho {
        if self.xopt_chirho(
            haskelujah_flags_chirho::extension_chirho::ExtensionChirho::DeepSubsumptionChirho,
        ) {
            DeepSubsumptionChirho::DeepChirho
        } else {
            DeepSubsumptionChirho::ShallowChirho
        }
    }
}
