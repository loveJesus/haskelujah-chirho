// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Axioms, which say that a type family's application, or a newtype, is another type:
//! `CoAxiom` and `CoAxBranch` of `compiler/GHC/Core/Coercion/Axiom.hs`. Only the equations
//! are here. No coercion is built from them, so a branch binds no coercion variables.
//! workflow: next-pipeline-chirho/front-end-chirho/checker-things-chirho

use std::fmt;
use std::hash::{Hash, Hasher};

use haskelujah_span_chirho::SpanChirho;
use haskelujah_syntax_chirho::hs_chirho::{NameChirho, RoleChirho};

use super::ty_con_chirho::TyConChirho;
use crate::checker_chirho::lazy_chirho::LazyChirho;
use crate::checker_chirho::types_chirho::{TyVarChirho, TypeChirho, mk_ty_var_tys_chirho};

/// One equation: for all `tvs`, the constructor at `lhs` is `rhs`.
#[derive(Clone, Debug)]
pub struct CoAxBranchChirho {
    pub cab_loc_chirho: SpanChirho,
    pub cab_tvs_chirho: Vec<TyVarChirho>,
    /// The variables a data instance's right-hand side was eta-reduced by.
    pub cab_eta_tvs_chirho: Vec<TyVarChirho>,
    pub cab_roles_chirho: Vec<RoleChirho>,
    pub cab_lhs_chirho: Vec<TypeChirho>,
    pub cab_rhs_chirho: TypeChirho,
    /// The earlier branches of the axiom, by their numbers, that could match where this one
    /// does and give something else.
    pub cab_incomps_chirho: Vec<usize>,
}

struct CoAxiomDataChirho {
    name_chirho: NameChirho,
    role_chirho: RoleChirho,
    ty_con_chirho: TyConChirho,
    branches_chirho: LazyChirho<Vec<CoAxBranchChirho>>,
    /// It belongs to a newtype and is not a declaration.
    is_implicit_chirho: bool,
}

/// `CoAxiom`: equal by the unique of its name.
#[derive(Clone, Copy)]
pub struct CoAxiomChirho(&'static CoAxiomDataChirho);

impl CoAxiomChirho {
    pub fn new_chirho(
        name_chirho: NameChirho,
        role_chirho: RoleChirho,
        ty_con_chirho: TyConChirho,
        branches_chirho: LazyChirho<Vec<CoAxBranchChirho>>,
    ) -> Self {
        Self::make_chirho(
            name_chirho,
            role_chirho,
            ty_con_chirho,
            branches_chirho,
            false,
        )
    }

    /// `mkNewTypeCoAxiom`.
    pub fn new_type_chirho(name_chirho: NameChirho, ty_con_chirho: TyConChirho) -> Self {
        let branches_chirho = LazyChirho::new_chirho(move || {
            let rep_chirho = ty_con_chirho.new_ty_con_rep_chirho();
            vec![CoAxBranchChirho {
                cab_loc_chirho: name_chirho.span_chirho(),
                cab_tvs_chirho: rep_chirho.nt_etad_vars_chirho.clone(),
                cab_eta_tvs_chirho: Vec::new(),
                cab_roles_chirho: rep_chirho.nt_etad_roles_chirho.clone(),
                cab_lhs_chirho: mk_ty_var_tys_chirho(&rep_chirho.nt_etad_vars_chirho),
                cab_rhs_chirho: rep_chirho.nt_etad_rhs_chirho,
                cab_incomps_chirho: Vec::new(),
            }]
        });
        Self::make_chirho(
            name_chirho,
            RoleChirho::RepresentationalChirho,
            ty_con_chirho,
            branches_chirho,
            true,
        )
    }

    fn make_chirho(
        name_chirho: NameChirho,
        role_chirho: RoleChirho,
        ty_con_chirho: TyConChirho,
        branches_chirho: LazyChirho<Vec<CoAxBranchChirho>>,
        is_implicit_chirho: bool,
    ) -> Self {
        Self(Box::leak(Box::new(CoAxiomDataChirho {
            name_chirho,
            role_chirho,
            ty_con_chirho,
            branches_chirho,
            is_implicit_chirho,
        })))
    }

    pub fn name_chirho(self) -> NameChirho {
        self.0.name_chirho
    }

    pub fn role_chirho(self) -> RoleChirho {
        self.0.role_chirho
    }

    pub fn ty_con_chirho(self) -> TyConChirho {
        self.0.ty_con_chirho
    }

    pub fn branches_chirho(self) -> &'static [CoAxBranchChirho] {
        &self.0.branches_chirho
    }

    /// `coAxiomSingleBranch`.
    ///
    /// # Panics
    ///
    /// If it is a closed family's with several equations, or none.
    pub fn single_branch_chirho(self) -> &'static CoAxBranchChirho {
        match self.branches_chirho() {
            [branch_chirho] => branch_chirho,
            _ => panic!("{self:?} does not have one branch"),
        }
    }

    pub fn is_implicit_chirho(self) -> bool {
        self.0.is_implicit_chirho
    }
}

impl PartialEq for CoAxiomChirho {
    fn eq(&self, other_chirho: &Self) -> bool {
        self.name_chirho() == other_chirho.name_chirho()
    }
}

impl Eq for CoAxiomChirho {}

impl Hash for CoAxiomChirho {
    fn hash<H: Hasher>(&self, state_chirho: &mut H) {
        self.name_chirho().hash(state_chirho);
    }
}

impl fmt::Debug for CoAxiomChirho {
    fn fmt(&self, f_chirho: &mut fmt::Formatter<'_>) -> fmt::Result {
        f_chirho.write_str(self.name_chirho().text_chirho())
    }
}
