// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Types with solved variables replaced: the first half of
//! `compiler/GHC/Tc/Zonk/TcType.hs`. The solutions are in the variables, so nothing here
//! needs an environment.
//! workflow: next-pipeline-chirho/front-end-chirho/constraint-solver-chirho

use crate::checker_chirho::things_chirho::{IdChirho, TyConChirho, mk_ty_con_kind_chirho};
use crate::checker_chirho::types_chirho::{
    ForAllTyBinderChirho, MetaDetailsChirho, ScaledChirho, TcLevelChirho, TyCoMapperChirho,
    TyVarChirho, TyVarSetChirho, TypeChirho, TypeFlagsChirho, VarBndrChirho, eq_type_chirho,
    get_ty_var_maybe_chirho, mk_ty_var_ty_chirho, ty_co_vars_of_type_chirho,
    ty_co_vars_of_types_chirho, ty_co_vars_of_types_list_chirho, type_kind_chirho,
};

struct ZonkerChirho;

impl TyCoMapperChirho for ZonkerChirho {
    fn ty_var_chirho(&mut self, var: TyVarChirho) -> TypeChirho {
        zonk_tc_ty_var_chirho(var)
    }

    fn enter_chirho(&mut self, binder_chirho: ForAllTyBinderChirho) -> TyVarChirho {
        zonk_ty_var_kind_chirho(binder_chirho.var_chirho)
    }

    fn leave_chirho(&mut self, _binder_chirho: ForAllTyBinderChirho) {}

    fn ty_con_chirho(&mut self, con_chirho: TyConChirho) -> TyConChirho {
        zonk_tc_ty_con_chirho(con_chirho)
    }

    fn skips_chirho(&self, ty_chirho: TypeChirho) -> bool {
        !ty_chirho.has_any_chirho(TypeFlagsChirho::META_CHIRHO)
    }
}

/// `zonkTcType`.
pub fn zonk_tc_type_chirho(ty_chirho: TypeChirho) -> TypeChirho {
    ZonkerChirho.map_type_chirho(ty_chirho)
}

/// `zonkTcTypes`.
pub fn zonk_tc_types_chirho(types_chirho: &[TypeChirho]) -> Vec<TypeChirho> {
    types_chirho
        .iter()
        .map(|ty_chirho| zonk_tc_type_chirho(*ty_chirho))
        .collect()
}

/// `zonkScaledTcType`.
pub fn zonk_scaled_tc_type_chirho(scaled_chirho: ScaledChirho) -> ScaledChirho {
    scaled_chirho.map_chirho(zonk_tc_type_chirho)
}

/// `zonkTcTyCon`: only a type constructor that is still being checked has a kind to zonk.
fn zonk_tc_ty_con_chirho(con_chirho: TyConChirho) -> TyConChirho {
    if !con_chirho.is_mono_tc_ty_con_chirho() {
        return con_chirho;
    }
    let kind_chirho = mk_ty_con_kind_chirho(
        con_chirho.ty_con_binders_chirho(),
        con_chirho.ty_con_res_kind_chirho(),
    );
    let zonked_chirho = zonk_tc_type_chirho(kind_chirho);
    if zonked_chirho.same_chirho(kind_chirho) {
        con_chirho
    } else {
        con_chirho.set_tc_ty_con_kind_chirho(zonked_chirho)
    }
}

/// `zonkTcTyVar`.
pub fn zonk_tc_ty_var_chirho(var: TyVarChirho) -> TypeChirho {
    let Some(solution_chirho) = var.solution_chirho() else {
        return mk_ty_var_ty_chirho(zonk_ty_var_kind_chirho(var));
    };
    let zonked_chirho = zonk_tc_type_chirho(solution_chirho);
    if let Some(meta_chirho) = var.meta_chirho() {
        meta_chirho
            .mtv_ref_chirho
            .set(MetaDetailsChirho::IndirectChirho(zonked_chirho));
    }
    zonked_chirho
}

/// `zonkTcTyVarToTcTyVar`.
///
/// # Panics
/// When the variable's solution is not a variable.
pub fn zonk_tc_ty_var_to_tc_ty_var_chirho(var: TyVarChirho) -> TyVarChirho {
    get_ty_var_maybe_chirho(zonk_tc_ty_var_chirho(var)).expect("a variable")
}

/// `zonkInvisTVBinder`.
pub fn zonk_tv_binder_chirho<F: Copy>(binder_chirho: VarBndrChirho<F>) -> VarBndrChirho<F> {
    binder_chirho.with_var_chirho(zonk_tc_ty_var_to_tc_ty_var_chirho(binder_chirho.var_chirho))
}

/// `zonkTyCoVarKind`.
pub fn zonk_ty_var_kind_chirho(var: TyVarChirho) -> TyVarChirho {
    let kind_chirho = var.kind_chirho();
    let zonked_chirho = zonk_tc_type_chirho(kind_chirho);
    if zonked_chirho.same_chirho(kind_chirho) {
        var
    } else {
        var.set_kind_chirho(zonked_chirho)
    }
}

/// `zonkTyCoVarsAndFV`.
pub fn zonk_ty_vars_and_fv_chirho(vars_chirho: &TyVarSetChirho) -> TyVarSetChirho {
    ty_co_vars_of_types_chirho(
        &vars_chirho
            .iter_chirho()
            .map(zonk_tc_ty_var_chirho)
            .collect::<Vec<_>>(),
    )
}

/// `zonkTyCoVarsAndFVList`.
pub fn zonk_ty_vars_and_fv_list_chirho(vars_chirho: &[TyVarChirho]) -> Vec<TyVarChirho> {
    ty_co_vars_of_types_list_chirho(
        &vars_chirho
            .iter()
            .map(|var| zonk_tc_ty_var_chirho(*var))
            .collect::<Vec<_>>(),
    )
}

/// `zonkTcTypeAndFV`.
pub fn zonk_tc_type_and_fv_chirho(ty_chirho: TypeChirho) -> TyVarSetChirho {
    ty_co_vars_of_type_chirho(zonk_tc_type_chirho(ty_chirho))
}

/// `zonkId`, `zonkEvVar`, `zonkCoVar`.
pub fn zonk_id_chirho(id_chirho: IdChirho) -> IdChirho {
    let ty_chirho = id_chirho.type_chirho();
    let zonked_chirho = zonk_tc_type_chirho(ty_chirho);
    if zonked_chirho.same_chirho(ty_chirho) {
        id_chirho
    } else {
        id_chirho.set_type_chirho(zonked_chirho)
    }
}

/// `writeMetaTyVar`: solves the variable. It has to be open, of the type's kind, and not
/// shallower than what it now stands for; tests run with these checks.
///
/// # Panics
/// When the variable is not a meta variable.
pub fn write_meta_ty_var_chirho(var: TyVarChirho, ty_chirho: TypeChirho) {
    let meta_chirho = var.meta_chirho().expect("a meta variable");
    debug_assert!(
        var.solution_chirho().is_none(),
        "double update of {var:?} with {ty_chirho:?}"
    );
    debug_assert!(
        !tc_type_level_chirho(zonk_tc_type_chirho(ty_chirho))
            .strictly_deeper_than_chirho(meta_chirho.mtv_tclvl_chirho),
        "{var:?} := {ty_chirho:?} breaks the order of levels"
    );
    debug_assert!(
        eq_type_chirho(
            zonk_tc_type_chirho(type_kind_chirho(zonk_tc_type_chirho(ty_chirho))),
            zonk_tc_type_chirho(var.kind_chirho())
        ),
        "ill-kinded update of {var:?} :: {:?} with {ty_chirho:?} :: {:?}",
        zonk_tc_type_chirho(var.kind_chirho()),
        type_kind_chirho(zonk_tc_type_chirho(ty_chirho)),
    );
    meta_chirho
        .mtv_ref_chirho
        .set(MetaDetailsChirho::IndirectChirho(ty_chirho));
}

/// `tcTypeLevel`: the deepest level of a variable of the type.
pub fn tc_type_level_chirho(ty_chirho: TypeChirho) -> TcLevelChirho {
    ty_co_vars_of_type_chirho(ty_chirho)
        .iter_chirho()
        .filter(|var| var.is_tc_ty_var_chirho())
        .fold(TcLevelChirho::TOP_CHIRHO, |level_chirho, var| {
            level_chirho.max_chirho(var.level_chirho())
        })
}
