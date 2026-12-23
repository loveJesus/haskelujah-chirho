// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Names for the type variables of a type that is shown or written to an interface:
//! `compiler/GHC/Core/TyCo/Tidy.hs`, and `TidyOccEnv` of `compiler/GHC/Types/Name/Occurrence.hs`.
//! workflow: next-pipeline-chirho/front-end-chirho/checker-things-chirho

use std::collections::hash_map::Entry;
use std::collections::{HashMap, HashSet};

use haskelujah_syntax_chirho::hs_chirho::{OccNameChirho, SymbolChirho};

use super::fvs_chirho::{scoped_sort_chirho, ty_co_vars_of_types_list_chirho};
use super::rep_chirho::{
    TypeChirho, TypeFlagsChirho, TypeNodeChirho, app_ty_chirho, mk_for_all_ty_chirho,
    mk_fun_ty_chirho, mk_ty_var_ty_chirho, ty_con_app_chirho,
};
use super::sets_chirho::TyVarEnvChirho;
use super::var_chirho::{TyVarChirho, VarBndrChirho};

/// `TidyOccEnv`: the spellings taken, and for each the number to try next.
#[derive(Clone, Default, Debug)]
pub struct TidyOccEnvChirho(HashMap<SymbolChirho, u64>);

impl TidyOccEnvChirho {
    /// `initTidyOccEnv`.
    pub fn new_chirho(taken_chirho: impl IntoIterator<Item = OccNameChirho>) -> Self {
        Self(
            taken_chirho
                .into_iter()
                .map(|occ_chirho| (occ_chirho.text_chirho, 1))
                .collect(),
        )
    }

    /// `avoidClashesOccEnv`: spellings that come twice are taken, so that each gets a
    /// number.
    pub fn avoid_clashes_chirho(&mut self, occs_chirho: impl IntoIterator<Item = OccNameChirho>) {
        let mut seen_once_chirho = HashSet::new();
        for occ_chirho in occs_chirho {
            let text_chirho = occ_chirho.text_chirho;
            if !self.0.contains_key(&text_chirho) && !seen_once_chirho.insert(text_chirho) {
                self.0.insert(text_chirho, 1);
            }
        }
    }

    /// `tidyOccName`: the spelling, or one like it that is free.
    pub fn tidy_occ_name_chirho(&mut self, occ_chirho: OccNameChirho) -> OccNameChirho {
        let text_chirho = occ_chirho.text_chirho;
        if let Entry::Vacant(place_chirho) = self.0.entry(text_chirho) {
            place_chirho.insert(1);
            return occ_chirho;
        }
        let base_chirho = text_chirho
            .text_chirho()
            .trim_end_matches(|character_chirho: char| character_chirho.is_ascii_digit());
        let numbered_chirho =
            |number_chirho: u64| SymbolChirho::new_chirho(&format!("{base_chirho}{number_chirho}"));
        let first_chirho = numbered_chirho(1);
        let mut number_chirho = match self.0.get(&first_chirho) {
            None => {
                self.0.insert(first_chirho, 2);
                return OccNameChirho::new_chirho(occ_chirho.space_chirho, first_chirho);
            }
            Some(number_chirho) => *number_chirho,
        };
        let mut step_chirho = 1;
        loop {
            let new_chirho = numbered_chirho(number_chirho);
            if !self.0.contains_key(&new_chirho) {
                self.0.insert(new_chirho, 1);
                self.0.insert(first_chirho, number_chirho + 1);
                return OccNameChirho::new_chirho(occ_chirho.space_chirho, new_chirho);
            }
            number_chirho += step_chirho;
            step_chirho += 1;
        }
    }

    /// `delTidyOccEnvList`.
    pub fn remove_all_chirho(&mut self, occs_chirho: &[OccNameChirho]) {
        for occ_chirho in occs_chirho {
            self.0.remove(&occ_chirho.text_chirho);
        }
    }

    /// `trimTidyOccEnv`: only these spellings.
    #[must_use]
    pub fn trim_chirho(&self, occs_chirho: impl IntoIterator<Item = OccNameChirho>) -> Self {
        Self(
            occs_chirho
                .into_iter()
                .filter_map(|occ_chirho| {
                    let number_chirho = self.0.get(&occ_chirho.text_chirho)?;
                    Some((occ_chirho.text_chirho, *number_chirho))
                })
                .collect(),
        )
    }
}

/// `TidyEnv`.
#[derive(Clone, Default, Debug)]
pub struct TidyEnvChirho {
    pub occs_chirho: TidyOccEnvChirho,
    pub vars_chirho: TyVarEnvChirho<TyVarChirho>,
}

/// `getHelpfulOccName`: a variable the checker made up gets a number at once.
fn helpful_occ_name_chirho(var_chirho: TyVarChirho) -> OccNameChirho {
    let name_chirho = var_chirho.name_chirho();
    let occ_chirho = name_chirho.occ_chirho();
    if name_chirho.is_system_chirho() && var_chirho.is_tc_ty_var_chirho() {
        OccNameChirho::tv_chirho(format!("{occ_chirho}0").as_str())
    } else {
        occ_chirho
    }
}

impl TidyEnvChirho {
    /// `avoidNameClashes`.
    pub fn avoid_name_clashes_chirho(&mut self, vars_chirho: &[TyVarChirho]) {
        self.occs_chirho
            .avoid_clashes_chirho(vars_chirho.iter().copied().map(helpful_occ_name_chirho));
    }

    /// `tidyVarBndr`.
    pub fn var_bndr_chirho(&mut self, var_chirho: TyVarChirho) -> TyVarChirho {
        let occ_chirho = self
            .occs_chirho
            .tidy_occ_name_chirho(helpful_occ_name_chirho(var_chirho));
        let kind_chirho = self.type_chirho(var_chirho.kind_chirho());
        let new_chirho = var_chirho
            .set_name_chirho(var_chirho.name_chirho().tidy_occ_chirho(occ_chirho))
            .set_kind_chirho(kind_chirho);
        self.vars_chirho.insert_chirho(var_chirho, new_chirho);
        new_chirho
    }

    /// `tidyVarBndrs`.
    pub fn var_bndrs_chirho(&mut self, vars_chirho: &[TyVarChirho]) -> Vec<TyVarChirho> {
        self.avoid_name_clashes_chirho(vars_chirho);
        vars_chirho
            .iter()
            .map(|var_chirho| self.var_bndr_chirho(*var_chirho))
            .collect()
    }

    /// `tidyForAllTyBinders`.
    pub fn binders_chirho<F: Copy>(
        &mut self,
        binders_chirho: &[VarBndrChirho<F>],
    ) -> Vec<VarBndrChirho<F>> {
        let vars_chirho = super::binder_vars_chirho(binders_chirho);
        binders_chirho
            .iter()
            .zip(self.var_bndrs_chirho(&vars_chirho))
            .map(|(binder_chirho, var_chirho)| binder_chirho.with_var_chirho(var_chirho))
            .collect()
    }

    /// `tidyFreeTyCoVarX`.
    pub fn free_ty_var_chirho(&mut self, var_chirho: TyVarChirho) -> TyVarChirho {
        match self.vars_chirho.get_chirho(var_chirho) {
            Some(new_chirho) => *new_chirho,
            None => self.var_bndr_chirho(var_chirho),
        }
    }

    /// `tidyFreeTyCoVarsX`.
    pub fn free_ty_vars_chirho(&mut self, vars_chirho: &[TyVarChirho]) -> Vec<TyVarChirho> {
        scoped_sort_chirho(vars_chirho)
            .into_iter()
            .map(|var_chirho| self.free_ty_var_chirho(var_chirho))
            .collect()
    }

    /// `tidyTyCoVarOcc`.
    pub fn ty_var_occ_chirho(&self, var_chirho: TyVarChirho) -> TyVarChirho {
        match self.vars_chirho.get_chirho(var_chirho) {
            Some(new_chirho) => *new_chirho,
            None => var_chirho.set_kind_chirho(self.type_chirho(var_chirho.kind_chirho())),
        }
    }

    /// `tidyType`.
    pub fn type_chirho(&self, type_chirho: TypeChirho) -> TypeChirho {
        if !type_chirho.has_any_chirho(TypeFlagsChirho::TY_VAR_CHIRHO) {
            return type_chirho;
        }
        match type_chirho.node_chirho() {
            TypeNodeChirho::LitTyChirho(_) => type_chirho,
            TypeNodeChirho::TyVarTyChirho(var_chirho) => {
                mk_ty_var_ty_chirho(self.ty_var_occ_chirho(var_chirho))
            }
            TypeNodeChirho::TyConAppChirho(con_chirho, arguments_chirho) => {
                ty_con_app_chirho(con_chirho, &self.types_chirho(arguments_chirho))
            }
            TypeNodeChirho::AppTyChirho(function_chirho, argument_chirho) => app_ty_chirho(
                self.type_chirho(function_chirho),
                self.type_chirho(argument_chirho),
            ),
            TypeNodeChirho::FunTyChirho {
                ft_af_chirho,
                ft_mult_chirho,
                ft_arg_chirho,
                ft_res_chirho,
            } => mk_fun_ty_chirho(
                ft_af_chirho,
                self.type_chirho(ft_mult_chirho),
                self.type_chirho(ft_arg_chirho),
                self.type_chirho(ft_res_chirho),
            ),
            TypeNodeChirho::ForAllTyChirho(..) => {
                // All the foralls at once, so that two of a name both get numbers.
                let mut binders_chirho = Vec::new();
                let mut body_chirho = type_chirho;
                while let TypeNodeChirho::ForAllTyChirho(binder_chirho, inner_chirho) =
                    body_chirho.node_chirho()
                {
                    binders_chirho.push(binder_chirho);
                    body_chirho = inner_chirho;
                }
                let mut inside_chirho = self.clone();
                let binders_chirho = inside_chirho.binders_chirho(&binders_chirho);
                binders_chirho.into_iter().rfold(
                    inside_chirho.type_chirho(body_chirho),
                    |body_chirho, binder_chirho| mk_for_all_ty_chirho(binder_chirho, body_chirho),
                )
            }
        }
    }

    /// `tidyTypes`.
    pub fn types_chirho(&self, types_chirho: &[TypeChirho]) -> Vec<TypeChirho> {
        types_chirho
            .iter()
            .map(|type_chirho| self.type_chirho(*type_chirho))
            .collect()
    }

    /// `tidyOpenTypesX`: names for the free variables too.
    pub fn open_types_chirho(&mut self, types_chirho: &[TypeChirho]) -> Vec<TypeChirho> {
        let free_chirho = self.free_ty_vars_chirho(&ty_co_vars_of_types_list_chirho(types_chirho));
        let inner_chirho = Self {
            occs_chirho: self.occs_chirho.trim_chirho(
                free_chirho
                    .iter()
                    .map(|var_chirho| var_chirho.name_chirho().occ_chirho()),
            ),
            vars_chirho: self.vars_chirho.clone(),
        };
        inner_chirho.types_chirho(types_chirho)
    }

    /// `tidyOpenTypeX`.
    pub fn open_type_chirho(&mut self, type_chirho: TypeChirho) -> TypeChirho {
        self.open_types_chirho(&[type_chirho])[0]
    }
}

/// `tidyTopType`.
pub fn tidy_top_type_chirho(type_chirho: TypeChirho) -> TypeChirho {
    TidyEnvChirho::default().type_chirho(type_chirho)
}

/// `tidyAvoiding`: tidies `thing` without these spellings, and gives an environment in
/// which they are free again.
pub fn tidy_avoiding_chirho<T>(
    avoid_chirho: &[OccNameChirho],
    tidy_chirho: impl FnOnce(&mut TidyEnvChirho, T),
    thing_chirho: T,
) -> TidyEnvChirho {
    let mut env_chirho = TidyEnvChirho {
        occs_chirho: TidyOccEnvChirho::new_chirho(avoid_chirho.iter().copied()),
        vars_chirho: TyVarEnvChirho::default(),
    };
    tidy_chirho(&mut env_chirho, thing_chirho);
    env_chirho.occs_chirho.remove_all_chirho(avoid_chirho);
    env_chirho
}
