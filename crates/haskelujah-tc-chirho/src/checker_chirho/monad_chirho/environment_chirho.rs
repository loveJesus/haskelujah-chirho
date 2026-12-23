// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! What the checker reads and adds to while it runs: `TcGblEnv`, `TcLclEnv` and the flags
//! that decide something. `compiler/GHC/Tc/Types.hs`, `compiler/GHC/Tc/Types/LclEnv.hs`.
//! workflow: next-pipeline-chirho/front-end-chirho/constraint-solver-chirho

use std::cell::RefCell;
use std::collections::HashSet;
use std::rc::Rc;

use haskelujah_flags_chirho::extension_chirho::{ExtensionChirho, ExtensionSetChirho};
use haskelujah_flags_chirho::warning_chirho::WarningFlagsChirho;
use haskelujah_span_chirho::SpanChirho;
use haskelujah_syntax_chirho::hs_chirho::{ModuleChirho, NameChirho};

use super::message_chirho::MessagesChirho;
use crate::checker_chirho::constraint_chirho::{ErrCtxtsChirho, WantedConstraintsChirho};
use crate::checker_chirho::environment_chirho::{FamInstEnvChirho, InstEnvChirho, InstEnvsChirho};
use crate::checker_chirho::types_chirho::{TcLevelChirho, TypeChirho};
use crate::rename_chirho::{RnGblEnvChirho, RnLclEnvChirho};

/// The part of GHC's `DynFlags` that the checker's answers depend on.
#[derive(Clone, Debug)]
pub struct TcTopEnvChirho {
    pub extensions_chirho: ExtensionSetChirho,
    pub warnings_chirho: WarningFlagsChirho,
    /// `-fdefer-type-errors`.
    pub defer_type_errors_chirho: bool,
    /// `-fdefer-typed-holes`.
    pub defer_typed_holes_chirho: bool,
    /// `-fdefer-out-of-scope-variables`.
    pub defer_out_of_scope_chirho: bool,
    /// `-XSafe` or `-XTrustworthy`.
    pub safe_haskell_chirho: bool,
    /// `safeImportsOn`: a `safe` import may be written, since a mode of Safe Haskell is on.
    pub safe_imports_chirho: bool,
    /// `-fsolve-constant-dicts`, on with optimisation.
    pub solve_constant_dicts_chirho: bool,
    /// `-fspecialise-incoherents`.
    pub specialise_incoherents_chirho: bool,
    /// `-fgivens-expansion-fuel`.
    pub givens_fuel_chirho: u32,
    /// `-fwanteds-expansion-fuel`.
    pub wanteds_fuel_chirho: u32,
    /// `-fqcs-expansion-fuel`.
    pub qcs_fuel_chirho: u32,
    /// `-freduction-depth`; `u32::MAX` for no limit.
    pub reduction_depth_chirho: u32,
    /// `-fconstraint-solver-iterations`; `u32::MAX` for no limit.
    pub solver_iterations_chirho: u32,
}

impl TcTopEnvChirho {
    /// GHC's defaults (`compiler/GHC/Settings/Constants.hs`) with these extensions.
    pub fn new_chirho(extensions_chirho: ExtensionSetChirho) -> Self {
        Self {
            extensions_chirho,
            warnings_chirho: WarningFlagsChirho::default(),
            defer_type_errors_chirho: false,
            defer_typed_holes_chirho: false,
            defer_out_of_scope_chirho: false,
            safe_haskell_chirho: false,
            safe_imports_chirho: false,
            solve_constant_dicts_chirho: false,
            specialise_incoherents_chirho: true,
            givens_fuel_chirho: 3,
            wanteds_fuel_chirho: 1,
            qcs_fuel_chirho: 3,
            reduction_depth_chirho: 200,
            solver_iterations_chirho: 4,
        }
    }

    /// `xopt`.
    pub fn xopt_chirho(&self, extension_chirho: ExtensionChirho) -> bool {
        self.extensions_chirho.contains_chirho(extension_chirho)
    }

    /// `unifyErrorsAreDeferred`: whether some error may end up in the program.
    pub fn defers_something_chirho(&self) -> bool {
        self.defer_type_errors_chirho
            || self.defer_typed_holes_chirho
            || self.defer_out_of_scope_chirho
    }
}

/// `ClassDefaults`: the types to try for a class.
#[derive(Clone, Debug)]
pub struct ClassDefaultsChirho {
    pub cd_class_chirho: NameChirho,
    pub cd_types_chirho: Vec<TypeChirho>,
}

/// `TcGblEnv`: the module being checked. What is large in it is shared, so that a scope can
/// have its own.
#[derive(Clone)]
pub struct TcGblEnvChirho {
    pub tcg_mod_chirho: ModuleChirho,
    pub tcg_inst_env_chirho: Rc<InstEnvChirho>,
    pub tcg_fam_inst_env_chirho: Rc<FamInstEnvChirho>,
    /// `tcVisibleOrphanMods`: the modules below this one.
    pub tcg_visible_chirho: Rc<HashSet<ModuleChirho>>,
    /// The names, which the renamer looks after.
    pub tcg_rn_chirho: RnGblEnvChirho,
    /// `tcg_default`: from `default` declarations, here or imported.
    pub tcg_default_chirho: Rc<Vec<ClassDefaultsChirho>>,
}

impl TcGblEnvChirho {
    /// The environment of a module before anything is known of it.
    pub fn new_chirho(module_chirho: ModuleChirho, names_chirho: RnGblEnvChirho) -> Self {
        Self {
            tcg_mod_chirho: module_chirho,
            tcg_inst_env_chirho: Rc::default(),
            tcg_fam_inst_env_chirho: Rc::default(),
            tcg_visible_chirho: Rc::default(),
            tcg_rn_chirho: names_chirho,
            tcg_default_chirho: Rc::default(),
        }
    }

    /// `tcGetInstEnvs`.
    pub fn inst_envs_chirho(&self) -> InstEnvsChirho<'_> {
        InstEnvsChirho {
            local_chirho: &self.tcg_inst_env_chirho,
            visible_chirho: &self.tcg_visible_chirho,
        }
    }
}

/// `TcLclEnv`: where the checker stands. A scope makes another one on the stack.
#[derive(Clone)]
pub struct TcLclEnvChirho<'a> {
    pub tcl_loc_chirho: SpanChirho,
    pub tcl_ctxt_chirho: ErrCtxtsChirho,
    pub tcl_in_gen_code_chirho: bool,
    pub tcl_tclvl_chirho: TcLevelChirho,
    /// Whether the code is in a typed Template Haskell quotation (`TypedBrack` of
    /// `tcl_th_ctxt`), where representations need not be known.
    pub tcl_typed_bracket_chirho: bool,
    /// The names in scope here.
    pub tcl_rn_chirho: RnLclEnvChirho,
    /// Where new constraints go.
    pub tcl_lie_chirho: &'a RefCell<WantedConstraintsChirho>,
    /// Where messages go.
    pub tcl_errs_chirho: &'a RefCell<MessagesChirho>,
}

impl<'a> TcLclEnvChirho<'a> {
    /// The outermost scope of a declaration.
    pub fn new_chirho(
        lie_chirho: &'a RefCell<WantedConstraintsChirho>,
        errs_chirho: &'a RefCell<MessagesChirho>,
    ) -> Self {
        Self {
            tcl_loc_chirho: SpanChirho::DUMMY_CHIRHO,
            tcl_ctxt_chirho: ErrCtxtsChirho::default(),
            tcl_in_gen_code_chirho: false,
            tcl_tclvl_chirho: TcLevelChirho::TOP_CHIRHO,
            tcl_typed_bracket_chirho: false,
            tcl_rn_chirho: RnLclEnvChirho::default(),
            tcl_lie_chirho: lie_chirho,
            tcl_errs_chirho: errs_chirho,
        }
    }
}
