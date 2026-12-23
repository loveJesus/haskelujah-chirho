// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! What the renamer keeps in the checker's environments: the fields of `TcGblEnv` and
//! `TcLclEnv` that hold names (`compiler/GHC/Tc/Types.hs`, `compiler/GHC/Tc/Types/LclEnv.hs`),
//! Template Haskell's levels (`compiler/GHC/Tc/Types/TH.hs`), and the functions of the monad
//! that read and extend them.
//! workflow: next-pipeline-chirho/front-end-chirho/rename-chirho

use std::cell::RefCell;
use std::rc::Rc;

use haskelujah_flags_chirho::warning_chirho::WarningFlagChirho;
use haskelujah_span_chirho::SpanChirho;
use haskelujah_syntax_chirho::hs_chirho::{
    FixityChirho, LChirho, ModuleChirho, NameChirho, OccNameChirho, RdrNameChirho,
};

use super::import_chirho::{CompleteMatchChirho, ImportAvailsChirho};
use super::message_chirho::RnMessageChirho;
use super::pass_chirho::PendingRnSpliceChirho;
use super::reader_chirho::{
    FreeVarsChirho, GlobalRdrEnvChirho, GreChirho, LocalRdrEnvChirho, NameEnvChirho, NameSetChirho,
    ThLevelIndexChirho,
};
use crate::checker_chirho::monad_chirho::{
    FailedChirho, TcMChirho, TcMessageChirho, TcResultChirho, TcRnMessageChirho,
};
use crate::checker_chirho::things_chirho::{DataConChirho, FieldLabelChirho};

/// `HscSource`: what kind of file the module is.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum HscSourceChirho {
    HsSrcFileChirho,
    /// `.hs-boot`.
    HsBootFileChirho,
    /// `.hsig`.
    HsigFileChirho,
}

impl HscSourceChirho {
    /// `isHsBootOrSig`.
    pub fn is_boot_or_sig_chirho(self) -> bool {
        self != Self::HsSrcFileChirho
    }
}

/// `FixItem`: a fixity, with the operator as it is written.
#[derive(Clone, Copy, Debug)]
pub struct FixItemChirho {
    pub occ_chirho: OccNameChirho,
    pub fixity_chirho: FixityChirho,
}

/// `SpliceType`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SpliceTypeChirho {
    TypedChirho,
    UntypedChirho,
}

/// `PendingStuff`: what a quotation does with the splices inside it.
#[derive(Clone, Debug)]
pub enum PendingStuffChirho {
    /// In an untyped quotation the renamer collects them.
    RnPendingUntypedChirho(Rc<RefCell<Vec<PendingRnSpliceChirho>>>),
    /// In a typed one the checker does, so the renamer leaves them alone.
    RnPendingTypedChirho,
}

/// `ThLevel`: how many quotations and splices the code is in.
#[derive(Clone, Default, Debug)]
pub enum ThLevelChirho {
    /// Ordinary code.
    #[default]
    CompChirho,
    SpliceChirho(SpliceTypeChirho, Rc<ThLevelChirho>),
    /// In code that a splice being run looks at.
    RunSpliceChirho,
    BrackChirho(Rc<ThLevelChirho>, PendingStuffChirho),
}

impl ThLevelChirho {
    /// `topSpliceLevel`, and `topAnnLevel`.
    pub fn top_splice_chirho() -> Self {
        Self::SpliceChirho(SpliceTypeChirho::UntypedChirho, Rc::new(Self::CompChirho))
    }

    /// `thLevelIndex`.
    pub fn index_chirho(&self) -> ThLevelIndexChirho {
        match self {
            Self::CompChirho => ThLevelIndexChirho::TOP_CHIRHO,
            Self::SpliceChirho(_, outer_chirho) => outer_chirho.index_chirho().spliced_chirho(),
            Self::RunSpliceChirho => ThLevelIndexChirho::TOP_CHIRHO.spliced_chirho(),
            Self::BrackChirho(outer_chirho, _) => outer_chirho.index_chirho().quoted_chirho(),
        }
    }

    /// `isBrackLevel`.
    pub fn is_brack_chirho(&self) -> bool {
        matches!(self, Self::BrackChirho(..))
    }
}

/// The names of the module: the fields of `TcGblEnv` that the renamer fills.
#[derive(Clone, Debug)]
pub struct RnGblEnvChirho {
    pub tcg_src_chirho: HscSourceChirho,
    /// `tcg_rdr_env`: the names in scope at the top.
    pub tcg_rdr_env_chirho: Rc<GlobalRdrEnvChirho>,
    /// The level of each name declared here (the top-level part of `tcl_th_bndrs`).
    pub tcg_th_bndrs_chirho: Rc<NameEnvChirho<ThLevelIndexChirho>>,
    /// `tcg_fix_env`: fixities declared here.
    pub tcg_fix_env_chirho: Rc<NameEnvChirho<FixItemChirho>>,
    /// `tcg_used_gres`: uses of imported names, for the warning about unused imports.
    pub tcg_used_gres_chirho: Rc<RefCell<Vec<GreChirho>>>,
    /// `tcg_keep`: names used by code nobody wrote.
    pub tcg_keep_chirho: Rc<RefCell<NameSetChirho>>,
    /// `tcg_th_topnames`: names that Template Haskell declared at the top.
    pub tcg_th_topnames_chirho: Rc<RefCell<NameSetChirho>>,
    pub tcg_imports_chirho: Rc<ImportAvailsChirho>,
    /// `tcg_complete_match_env`: `COMPLETE` pragmas in scope.
    pub tcg_complete_matches_chirho: Rc<Vec<CompleteMatchChirho>>,
}

impl RnGblEnvChirho {
    pub fn new_chirho(source_chirho: HscSourceChirho) -> Self {
        Self {
            tcg_src_chirho: source_chirho,
            tcg_rdr_env_chirho: Rc::default(),
            tcg_th_bndrs_chirho: Rc::default(),
            tcg_fix_env_chirho: Rc::default(),
            tcg_used_gres_chirho: Rc::default(),
            tcg_keep_chirho: Rc::default(),
            tcg_th_topnames_chirho: Rc::default(),
            tcg_imports_chirho: Rc::default(),
            tcg_complete_matches_chirho: Rc::default(),
        }
    }

    /// Remembers a use, if the name was imported: `addUsedGRE NoDeprecationWarnings`.
    pub fn add_used_chirho(&self, gre_chirho: &GreChirho) {
        if gre_chirho.is_imported_chirho() {
            self.tcg_used_gres_chirho
                .borrow_mut()
                .push(gre_chirho.clone());
        }
    }

    /// Whether the constructor can be written here, so that `Coercible` may look through its
    /// newtype. A constructor that is used so counts as used.
    pub fn data_con_in_scope_chirho(&self, con_chirho: DataConChirho) -> bool {
        self.tcg_rdr_env_chirho
            .lookup_name_chirho(con_chirho.name_chirho())
            .inspect(|gre_chirho| self.add_used_chirho(gre_chirho))
            .is_some()
    }

    /// Whether the record field can be written here, so that `HasField` may select it. A
    /// field that is used so counts as used.
    pub fn field_in_scope_chirho(&self, label_chirho: &FieldLabelChirho) -> bool {
        self.tcg_rdr_env_chirho
            .lookup_field_label_chirho(label_chirho)
            .inspect(|gre_chirho| self.add_used_chirho(gre_chirho))
            .is_some()
    }
}

/// The names of the scope: the fields of `TcLclCtxt` that the renamer fills.
#[derive(Clone, Default, Debug)]
pub struct RnLclEnvChirho {
    /// `tcl_rdr`, which knows the level of each of its names too (`tcl_th_bndrs`).
    pub tcl_rdr_chirho: LocalRdrEnvChirho,
    pub tcl_th_ctxt_chirho: ThLevelChirho,
    /// `tcl_arrow_ctxt`: the scope around the `proc` the code is in.
    pub tcl_arrow_ctxt_chirho: Option<Rc<RnLclEnvChirho>>,
}

/// A result with the names it uses.
pub type RnResultChirho<T> = TcResultChirho<(T, FreeVarsChirho)>;

impl<'a> TcMChirho<'a> {
    /// `getModule`.
    pub fn module_chirho(self) -> ModuleChirho {
        self.gbl_chirho.tcg_mod_chirho
    }

    /// The renamer's part of `getGblEnv`.
    pub fn rn_gbl_chirho(self) -> &'a RnGblEnvChirho {
        &self.gbl_chirho.tcg_rn_chirho
    }

    /// `getGlobalRdrEnv`.
    pub fn global_rdr_chirho(self) -> &'a GlobalRdrEnvChirho {
        &self.gbl_chirho.tcg_rn_chirho.tcg_rdr_env_chirho
    }

    /// `getLocalRdrEnv`.
    pub fn local_rdr_chirho(self) -> &'a LocalRdrEnvChirho {
        &self.lcl_chirho.tcl_rn_chirho.tcl_rdr_chirho
    }

    /// `getThLevel`.
    pub fn th_level_chirho(self) -> &'a ThLevelChirho {
        &self.lcl_chirho.tcl_rn_chirho.tcl_th_ctxt_chirho
    }

    /// `setThLevel`.
    pub fn with_th_level_chirho<T>(
        self,
        level_chirho: ThLevelChirho,
        action_chirho: impl FnOnce(TcMChirho<'_>) -> T,
    ) -> T {
        self.with_lcl_chirho(
            |lcl_chirho| lcl_chirho.tcl_rn_chirho.tcl_th_ctxt_chirho = level_chirho,
            action_chirho,
        )
    }

    /// `setGblEnv`, of the renamer's part.
    pub fn with_rn_gbl_chirho<T>(
        self,
        rn_chirho: RnGblEnvChirho,
        action_chirho: impl FnOnce(TcMChirho<'_>) -> T,
    ) -> T {
        self.with_gbl_chirho(
            |gbl_chirho| gbl_chirho.tcg_rn_chirho = rn_chirho,
            action_chirho,
        )
    }

    /// `newArrowScope`.
    pub fn new_arrow_scope_chirho<T>(self, action_chirho: impl FnOnce(TcMChirho<'_>) -> T) -> T {
        let outer_chirho = Rc::new(self.lcl_chirho.tcl_rn_chirho.clone());
        self.with_lcl_chirho(
            |lcl_chirho| lcl_chirho.tcl_rn_chirho.tcl_arrow_ctxt_chirho = Some(outer_chirho),
            action_chirho,
        )
    }

    /// `escapeArrowScope`: an arrow does not see what the `proc` binds.
    pub fn escape_arrow_scope_chirho<T>(self, action_chirho: impl FnOnce(TcMChirho<'_>) -> T) -> T {
        self.with_lcl_chirho(
            |lcl_chirho| {
                let rn_chirho = &mut lcl_chirho.tcl_rn_chirho;
                if let Some(outer_chirho) = rn_chirho.tcl_arrow_ctxt_chirho.take() {
                    rn_chirho.tcl_rdr_chirho = outer_chirho.tcl_rdr_chirho.clone();
                    rn_chirho.tcl_arrow_ctxt_chirho = outer_chirho.tcl_arrow_ctxt_chirho.clone();
                }
            },
            action_chirho,
        )
    }

    // Messages.

    /// `addErrAt`.
    pub fn add_rn_err_at_chirho(self, span_chirho: SpanChirho, message_chirho: RnMessageChirho) {
        self.report_chirho(TcMessageChirho {
            span_chirho: if span_chirho.is_valid_chirho() {
                span_chirho
            } else {
                self.lcl_chirho.tcl_loc_chirho
            },
            ctxt_chirho: self.lcl_chirho.tcl_ctxt_chirho.clone(),
            is_error_chirho: true,
            diagnostic_chirho: message_chirho.into(),
        });
    }

    /// `addErr`.
    pub fn add_rn_err_chirho(self, message_chirho: RnMessageChirho) {
        self.add_err_chirho(message_chirho.into());
    }

    /// `failWith`.
    pub fn fail_rn_chirho<T>(self, message_chirho: RnMessageChirho) -> TcResultChirho<T> {
        self.fail_with_chirho(message_chirho.into())
    }

    /// `failAt`.
    pub fn fail_rn_at_chirho<T>(
        self,
        span_chirho: SpanChirho,
        message_chirho: RnMessageChirho,
    ) -> TcResultChirho<T> {
        self.add_rn_err_at_chirho(span_chirho, message_chirho);
        Err(FailedChirho)
    }

    /// `woptM`.
    pub fn wopt_chirho(self, flag_chirho: WarningFlagChirho) -> bool {
        self.top_chirho.warnings_chirho.contains_chirho(flag_chirho)
    }

    /// `addDiagnosticAt`, of a warning that has a flag.
    pub fn warn_at_chirho(
        self,
        flag_chirho: WarningFlagChirho,
        span_chirho: SpanChirho,
        message_chirho: RnMessageChirho,
    ) {
        if self.wopt_chirho(flag_chirho) {
            self.add_rn_warning_at_chirho(span_chirho, message_chirho);
        }
    }

    /// `addDiagnosticAt`, of a warning that is always given.
    pub fn add_rn_warning_at_chirho(
        self,
        span_chirho: SpanChirho,
        message_chirho: RnMessageChirho,
    ) {
        self.report_chirho(TcMessageChirho {
            span_chirho: if span_chirho.is_valid_chirho() {
                span_chirho
            } else {
                self.lcl_chirho.tcl_loc_chirho
            },
            ctxt_chirho: self.lcl_chirho.tcl_ctxt_chirho.clone(),
            is_error_chirho: false,
            diagnostic_chirho: message_chirho.into(),
        });
    }

    /// `addDiagnostic`, of a warning that has a flag.
    pub fn warn_chirho(self, flag_chirho: WarningFlagChirho, message_chirho: RnMessageChirho) {
        self.warn_at_chirho(flag_chirho, self.lcl_chirho.tcl_loc_chirho, message_chirho);
    }

    /// `wrapLocMA`: works on what is there, at its place.
    pub fn wrap_loc_chirho<A, B>(
        self,
        located_chirho: &LChirho<A>,
        action_chirho: impl FnOnce(TcMChirho<'_>, &A) -> B,
    ) -> LChirho<B> {
        LChirho::new_chirho(
            located_chirho.span_chirho,
            self.set_src_span_chirho(located_chirho.span_chirho, |tcm_chirho| {
                action_chirho(tcm_chirho, &located_chirho.node_chirho)
            }),
        )
    }

    // Names.

    /// `lookupLocalOccThLvl_maybe`: whether the name is bound at the top, and its level.
    /// Nothing for an imported name.
    pub fn local_level_chirho(self, name_chirho: NameChirho) -> Option<(bool, ThLevelIndexChirho)> {
        self.local_rdr_chirho()
            .level_of_chirho(name_chirho)
            .map(|level_chirho| (false, level_chirho))
            .or_else(|| {
                self.rn_gbl_chirho()
                    .tcg_th_bndrs_chirho
                    .get(&name_chirho)
                    .map(|level_chirho| (true, *level_chirho))
            })
    }

    /// `lookupLocalOccRn_maybe`.
    pub fn lookup_local_chirho(self, rdr_chirho: RdrNameChirho) -> Option<NameChirho> {
        self.local_rdr_chirho().lookup_chirho(rdr_chirho)
    }
}

impl From<RnMessageChirho> for TcRnMessageChirho {
    fn from(message_chirho: RnMessageChirho) -> Self {
        Self::RenamerChirho(Box::new(message_chirho))
    }
}
