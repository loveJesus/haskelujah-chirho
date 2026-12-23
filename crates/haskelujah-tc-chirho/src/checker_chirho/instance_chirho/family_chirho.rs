// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Data family instances and newtypes, seen from the scope of the program:
//! `compiler/GHC/Tc/Instance/Family.hs`.
//! workflow: next-pipeline-chirho/front-end-chirho/constraint-solver-chirho

use crate::checker_chirho::environment_chirho::{
    NormaliseStepResultChirho, RecTcCheckerChirho, lookup_fam_inst_env_chirho,
    top_normalise_type_x_chirho, unwrap_new_type_stepper_chirho,
};
use crate::checker_chirho::monad_chirho::TcMChirho;
use crate::checker_chirho::things_chirho::TyConChirho;
use crate::checker_chirho::types_chirho::TypeChirho;

impl TcMChirho<'_> {
    /// `tcLookupDataFamInst_maybe`: the instance's own type constructor and its arguments.
    pub fn lookup_data_fam_inst_maybe_chirho(
        self,
        con_chirho: TyConChirho,
        args_chirho: &[TypeChirho],
    ) -> Option<(TyConChirho, Vec<TypeChirho>)> {
        if !con_chirho.is_data_family_ty_con_chirho() {
            return None;
        }
        let found_chirho = lookup_fam_inst_env_chirho(
            &self.gbl_chirho.tcg_fam_inst_env_chirho,
            con_chirho,
            args_chirho,
        )
        .into_iter()
        .next()?;
        let rep_chirho = found_chirho
            .instance_chirho
            .rep_ty_con_maybe_chirho()
            .expect("a data family's instance has a type constructor");
        Some((rep_chirho, found_chirho.types_chirho))
    }

    /// `tcLookupDataFamInst`: the type itself if it is of no data family.
    pub fn lookup_data_fam_inst_chirho(
        self,
        con_chirho: TyConChirho,
        args_chirho: &[TypeChirho],
    ) -> (TyConChirho, Vec<TypeChirho>) {
        self.lookup_data_fam_inst_maybe_chirho(con_chirho, args_chirho)
            .unwrap_or_else(|| (con_chirho, args_chirho.to_vec()))
    }

    /// `tcTopNormaliseNewTypeTF_maybe`: opens the newtypes at the head whose constructors
    /// are in scope, those of data instances too.
    pub fn top_normalise_new_type_maybe_chirho(self, ty_chirho: TypeChirho) -> Option<TypeChirho> {
        let unwrap_chirho = |seen_chirho: &mut RecTcCheckerChirho,
                             con_chirho: TyConChirho,
                             args_chirho: &[TypeChirho]| {
            let in_scope_chirho =
                con_chirho
                    .new_ty_con_data_con_maybe_chirho()
                    .is_some_and(|data_con_chirho| {
                        self.gbl_chirho
                            .tcg_scope_chirho
                            .data_con_in_scope_chirho(data_con_chirho)
                    });
            if in_scope_chirho {
                unwrap_new_type_stepper_chirho(seen_chirho, con_chirho, args_chirho)
            } else {
                NormaliseStepResultChirho::DoneChirho
            }
        };
        top_normalise_type_x_chirho(
            |seen_chirho, con_chirho, args_chirho| match unwrap_chirho(
                seen_chirho,
                con_chirho,
                args_chirho,
            ) {
                NormaliseStepResultChirho::DoneChirho => {
                    match self.lookup_data_fam_inst_maybe_chirho(con_chirho, args_chirho) {
                        Some((rep_chirho, rep_args_chirho)) => {
                            unwrap_chirho(seen_chirho, rep_chirho, &rep_args_chirho)
                        }
                        None => NormaliseStepResultChirho::DoneChirho,
                    }
                }
                step_chirho => step_chirho,
            },
            ty_chirho,
        )
    }
}
