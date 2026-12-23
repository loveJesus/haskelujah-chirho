// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Constraints as types: `compiler/GHC/Core/Predicate.hs`, with what
//! `compiler/GHC/Tc/Utils/TcType.hs` adds about superclasses and instance heads.
//! workflow: next-pipeline-chirho/front-end-chirho/checker-things-chirho

use haskelujah_syntax_chirho::hs_chirho::{NameChirho, RoleChirho};

use super::builtin_chirho::{TyConKeyChirho, ty_con_chirho};
use super::class_chirho::ClassChirho;
use super::id_chirho::IdChirho;
use super::ty_con_chirho::TyConChirho;
use crate::checker_chirho::types_chirho::{
    KindChirho, PredTypeChirho, TyVarChirho, TyVarSetChirho, TypeChirho, TypeOrConstraintChirho,
    drop_for_alls_chirho, eq_type_chirho, filter_out_invisible_types_chirho, fun_result_ty_chirho,
    get_ty_var_maybe_chirho, is_for_all_ty_chirho, is_lit_ty_chirho, is_str_lit_ty_chirho,
    is_ty_var_ty_chirho, mk_ty_con_app_chirho, mk_ty_var_ty_chirho, pi_result_tys_chirho,
    split_for_all_ty_vars_chirho, split_fun_tys_chirho, split_ty_con_app_maybe_chirho,
    subst_theta_with_chirho, tc_eq_ty_con_apps_chirho, tc_split_app_ty_maybe_chirho,
    tc_split_for_all_invis_ty_vars_chirho, tc_split_ty_con_app_maybe_chirho,
    ty_co_vars_of_type_chirho, ty_con_app_ty_con_maybe_chirho, type_kind_chirho,
    type_type_or_constraint_chirho,
};

/// `EqRel`.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum EqRelChirho {
    /// `~#`
    NomEqChirho,
    /// `~R#`
    ReprEqChirho,
}

impl EqRelChirho {
    /// `eqRelRole`.
    pub fn role_chirho(self) -> RoleChirho {
        match self {
            Self::NomEqChirho => RoleChirho::NominalChirho,
            Self::ReprEqChirho => RoleChirho::RepresentationalChirho,
        }
    }

    /// The relation of `mkEqPredRole`.
    ///
    /// # Panics
    /// For the phantom role, whose equalities need no evidence.
    pub fn of_role_chirho(role_chirho: RoleChirho) -> Self {
        match role_chirho {
            RoleChirho::NominalChirho => Self::NomEqChirho,
            RoleChirho::RepresentationalChirho => Self::ReprEqChirho,
            RoleChirho::PhantomChirho => panic!("an equality at the phantom role"),
        }
    }
}

/// `Pred`: the sorts of constraint.
#[derive(Clone, Debug)]
pub enum PredChirho {
    ClassPredChirho(ClassChirho, &'static [TypeChirho]),
    EqPredChirho(EqRelChirho, TypeChirho, TypeChirho),
    /// A variable at the head, or a type family.
    IrredPredChirho(PredTypeChirho),
    /// `forall tvs. theta => pred`.
    ForAllPredChirho(Vec<TyVarChirho>, Vec<PredTypeChirho>, PredTypeChirho),
}

fn eq_rel_key_chirho(con_chirho: TyConChirho) -> Option<EqRelChirho> {
    match con_chirho.key_chirho()? {
        TyConKeyChirho::EqPrimKeyChirho => Some(EqRelChirho::NomEqChirho),
        TyConKeyChirho::EqReprPrimKeyChirho => Some(EqRelChirho::ReprEqChirho),
        _ => None,
    }
}

/// `classifyPredType`.
pub fn classify_pred_type_chirho(pred_chirho: PredTypeChirho) -> PredChirho {
    if let Some((con_chirho, args_chirho)) = split_ty_con_app_maybe_chirho(pred_chirho) {
        if let ([_, _, left_chirho, right_chirho], Some(rel_chirho)) =
            (args_chirho, eq_rel_key_chirho(con_chirho))
        {
            return PredChirho::EqPredChirho(rel_chirho, *left_chirho, *right_chirho);
        }
        if let Some(class_chirho) = con_chirho.ty_con_class_maybe_chirho() {
            return PredChirho::ClassPredChirho(class_chirho, args_chirho);
        }
    }
    let (vars_chirho, rho_chirho) = split_for_all_ty_vars_chirho(pred_chirho);
    let (theta_chirho, head_chirho) = split_fun_tys_chirho(rho_chirho);
    if vars_chirho.is_empty() && theta_chirho.is_empty() {
        return PredChirho::IrredPredChirho(pred_chirho);
    }
    PredChirho::ForAllPredChirho(
        vars_chirho,
        theta_chirho
            .iter()
            .map(|pred_chirho| pred_chirho.scaled_thing_chirho)
            .collect(),
        head_chirho,
    )
}

/// `isPredTy`: its kind is `CONSTRAINT r`.
pub fn is_pred_ty_chirho(type_chirho: TypeChirho) -> bool {
    type_type_or_constraint_chirho(type_chirho) == TypeOrConstraintChirho::ConstraintLikeChirho
}

fn pred_eq_rel_chirho(pred_chirho: PredTypeChirho) -> Option<EqRelChirho> {
    eq_rel_key_chirho(ty_con_app_ty_con_maybe_chirho(pred_chirho)?)
}

/// `isEqPred`: a primitive equality, nominal or representational.
pub fn is_eq_pred_chirho(pred_chirho: PredTypeChirho) -> bool {
    pred_eq_rel_chirho(pred_chirho).is_some()
}

/// `isSimplePredTy`: a class constraint or a primitive equality.
pub fn is_simple_pred_ty_chirho(pred_chirho: PredTypeChirho) -> bool {
    is_eq_pred_chirho(pred_chirho) || is_class_pred_chirho(pred_chirho)
}

/// `predTypeEqRel`.
pub fn pred_type_eq_rel_chirho(pred_chirho: PredTypeChirho) -> EqRelChirho {
    pred_eq_rel_chirho(pred_chirho).unwrap_or(EqRelChirho::NomEqChirho)
}

/// `mkClassPred`.
pub fn mk_class_pred_chirho(
    class_chirho: ClassChirho,
    args_chirho: &[TypeChirho],
) -> PredTypeChirho {
    mk_ty_con_app_chirho(class_chirho.class_ty_con_chirho(), args_chirho)
}

/// `isClassPred`, which is also `isDictTy`.
pub fn is_class_pred_chirho(pred_chirho: PredTypeChirho) -> bool {
    ty_con_app_ty_con_maybe_chirho(pred_chirho).is_some_and(TyConChirho::is_class_ty_con_chirho)
}

/// `isEqClassPred`: `~`, `~~` or `Coercible`.
pub fn is_eq_class_pred_chirho(pred_chirho: PredTypeChirho) -> bool {
    get_class_pred_tys_maybe_chirho(pred_chirho)
        .is_some_and(|(class_chirho, _)| is_equality_class_chirho(class_chirho))
}

/// `isEqualityClass`.
pub fn is_equality_class_chirho(class_chirho: ClassChirho) -> bool {
    matches!(
        class_chirho.class_ty_con_chirho().key_chirho(),
        Some(
            TyConKeyChirho::HeqKeyChirho
                | TyConKeyChirho::EqKeyChirho
                | TyConKeyChirho::CoercibleKeyChirho
        )
    )
}

/// `isCTupleClass`.
pub fn is_c_tuple_class_chirho(class_chirho: ClassChirho) -> bool {
    class_chirho.class_ty_con_chirho().is_tuple_ty_con_chirho()
}

/// `getClassPredTys_maybe`.
pub fn get_class_pred_tys_maybe_chirho(
    pred_chirho: PredTypeChirho,
) -> Option<(ClassChirho, &'static [TypeChirho])> {
    let (con_chirho, args_chirho) = split_ty_con_app_maybe_chirho(pred_chirho)?;
    Some((con_chirho.ty_con_class_maybe_chirho()?, args_chirho))
}

/// `classMethodTy`: a method's type without its class's variables and constraint.
pub fn class_method_ty_chirho(selector_chirho: IdChirho) -> TypeChirho {
    fun_result_ty_chirho(drop_for_alls_chirho(selector_chirho.type_chirho()))
}

/// `classMethodInstTy`: that type at the class's arguments.
pub fn class_method_inst_ty_chirho(
    selector_chirho: IdChirho,
    args_chirho: &[TypeChirho],
) -> TypeChirho {
    fun_result_ty_chirho(pi_result_tys_chirho(
        selector_chirho.type_chirho(),
        args_chirho,
    ))
}

/// `mkNomEqPred`.
pub fn mk_nom_eq_pred_chirho(left_chirho: TypeChirho, right_chirho: TypeChirho) -> PredTypeChirho {
    mk_eq_pred_chirho(EqRelChirho::NomEqChirho, left_chirho, right_chirho)
}

/// `mkReprEqPred`.
pub fn mk_repr_eq_pred_chirho(left_chirho: TypeChirho, right_chirho: TypeChirho) -> PredTypeChirho {
    mk_eq_pred_chirho(EqRelChirho::ReprEqChirho, left_chirho, right_chirho)
}

/// `mkEqPred`.
pub fn mk_eq_pred_chirho(
    rel_chirho: EqRelChirho,
    left_chirho: TypeChirho,
    right_chirho: TypeChirho,
) -> PredTypeChirho {
    let key_chirho = match rel_chirho {
        EqRelChirho::NomEqChirho => TyConKeyChirho::EqPrimKeyChirho,
        EqRelChirho::ReprEqChirho => TyConKeyChirho::EqReprPrimKeyChirho,
    };
    mk_ty_con_app_chirho(
        ty_con_chirho(key_chirho),
        &[
            type_kind_chirho(left_chirho),
            type_kind_chirho(right_chirho),
            left_chirho,
            right_chirho,
        ],
    )
}

/// `getEqPredTys_maybe`.
pub fn get_eq_pred_tys_maybe_chirho(
    pred_chirho: PredTypeChirho,
) -> Option<(EqRelChirho, TypeChirho, TypeChirho)> {
    match classify_pred_type_chirho(pred_chirho) {
        PredChirho::EqPredChirho(rel_chirho, left_chirho, right_chirho) => {
            Some((rel_chirho, left_chirho, right_chirho))
        }
        _ => None,
    }
}

/// `boxEqPred`: a primitive equality as the class constraint a program can write.
pub fn box_eq_pred_chirho(
    rel_chirho: EqRelChirho,
    left_chirho: TypeChirho,
    right_chirho: TypeChirho,
) -> Option<(ClassChirho, Vec<TypeChirho>)> {
    let left_kind_chirho = type_kind_chirho(left_chirho);
    let right_kind_chirho = type_kind_chirho(right_chirho);
    let same_kind_chirho = eq_type_chirho(left_kind_chirho, right_kind_chirho);
    let (key_chirho, kinds_chirho) = match (rel_chirho, same_kind_chirho) {
        (EqRelChirho::NomEqChirho, true) => (TyConKeyChirho::EqKeyChirho, vec![left_kind_chirho]),
        (EqRelChirho::NomEqChirho, false) => (
            TyConKeyChirho::HeqKeyChirho,
            vec![left_kind_chirho, right_kind_chirho],
        ),
        (EqRelChirho::ReprEqChirho, true) => {
            (TyConKeyChirho::CoercibleKeyChirho, vec![left_kind_chirho])
        }
        (EqRelChirho::ReprEqChirho, false) => return None,
    };
    let mut args_chirho = kinds_chirho;
    args_chirho.extend([left_chirho, right_chirho]);
    Some((
        ty_con_chirho(key_chirho).ty_con_class_maybe_chirho()?,
        args_chirho,
    ))
}

// Implicit parameters.

/// `isIPClass`.
pub fn is_ip_class_chirho(class_chirho: ClassChirho) -> bool {
    class_chirho
        .class_ty_con_chirho()
        .has_key_chirho(TyConKeyChirho::IpKeyChirho)
}

/// `isIPPred_maybe`: the parameter's name, as a type, and its type.
pub fn is_ip_pred_maybe_chirho(
    class_chirho: ClassChirho,
    args_chirho: &[TypeChirho],
) -> Option<(TypeChirho, TypeChirho)> {
    match args_chirho {
        [name_chirho, type_chirho] if is_ip_class_chirho(class_chirho) => {
            Some((*name_chirho, *type_chirho))
        }
        _ => None,
    }
}

fn ip_name_at_chirho(
    class_chirho: ClassChirho,
    args_chirho: &[TypeChirho],
    key_chirho: TyConKeyChirho,
) -> Option<&'static [u32]> {
    let (name_chirho, type_chirho) = is_ip_pred_maybe_chirho(class_chirho, args_chirho)?;
    ty_con_app_ty_con_maybe_chirho(type_chirho)
        .filter(|con_chirho| con_chirho.has_key_chirho(key_chirho))
        .and_then(|_| is_str_lit_ty_chirho(name_chirho))
}

/// `isCallStackPred`: the name of an implicit parameter whose type is `CallStack`.
pub fn is_call_stack_pred_chirho(
    class_chirho: ClassChirho,
    args_chirho: &[TypeChirho],
) -> Option<&'static [u32]> {
    ip_name_at_chirho(
        class_chirho,
        args_chirho,
        TyConKeyChirho::CallStackKeyChirho,
    )
}

/// `isExceptionContextPred`: the same for `ExceptionContext`.
pub fn is_exception_context_pred_chirho(
    class_chirho: ClassChirho,
    args_chirho: &[TypeChirho],
) -> Option<&'static [u32]> {
    ip_name_at_chirho(
        class_chirho,
        args_chirho,
        TyConKeyChirho::ExceptionContextKeyChirho,
    )
}

/// `couldBeIPLike`: it is an implicit parameter or has one among its superclasses.
pub fn could_be_ip_like_chirho(pred_chirho: PredTypeChirho) -> bool {
    might_mention_ip_1_chirho(&mut Vec::new(), &|_| true, &|_| true, pred_chirho)
}

/// `mightMentionIP`: the same of one whose name and type satisfy the conditions.
pub fn might_mention_ip_chirho(
    name_condition_chirho: &dyn Fn(TypeChirho) -> bool,
    type_condition_chirho: &dyn Fn(TypeChirho) -> bool,
    class_chirho: ClassChirho,
    args_chirho: &[TypeChirho],
) -> bool {
    might_mention_ip_x_chirho(
        &mut Vec::new(),
        name_condition_chirho,
        type_condition_chirho,
        class_chirho,
        args_chirho,
    )
}

fn might_mention_ip_x_chirho(
    seen_chirho: &mut Vec<ClassChirho>,
    name_condition_chirho: &dyn Fn(TypeChirho) -> bool,
    type_condition_chirho: &dyn Fn(TypeChirho) -> bool,
    class_chirho: ClassChirho,
    args_chirho: &[TypeChirho],
) -> bool {
    if let Some((name_chirho, type_chirho)) = is_ip_pred_maybe_chirho(class_chirho, args_chirho) {
        return name_condition_chirho(name_chirho) && type_condition_chirho(type_chirho);
    }
    class_chirho
        .class_sc_sel_ids_chirho()
        .iter()
        .any(|selector_chirho| {
            might_mention_ip_1_chirho(
                seen_chirho,
                name_condition_chirho,
                type_condition_chirho,
                class_method_inst_ty_chirho(*selector_chirho, args_chirho),
            )
        })
}

/// A class is looked into once on the way down, as `initIPRecTc` allows; a constraint tuple
/// as often as it comes.
fn might_mention_ip_1_chirho(
    seen_chirho: &mut Vec<ClassChirho>,
    name_condition_chirho: &dyn Fn(TypeChirho) -> bool,
    type_condition_chirho: &dyn Fn(TypeChirho) -> bool,
    pred_chirho: PredTypeChirho,
) -> bool {
    let Some((class_chirho, args_chirho)) = get_class_pred_tys_maybe_chirho(pred_chirho) else {
        return false;
    };
    let is_tuple_chirho = is_c_tuple_class_chirho(class_chirho);
    if !is_tuple_chirho && seen_chirho.contains(&class_chirho) {
        return false;
    }
    if !is_tuple_chirho {
        seen_chirho.push(class_chirho);
    }
    let found_chirho = might_mention_ip_x_chirho(
        seen_chirho,
        name_condition_chirho,
        type_condition_chirho,
        class_chirho,
        args_chirho,
    );
    if !is_tuple_chirho {
        seen_chirho.pop();
    }
    found_chirho
}

// Instance heads.

/// `tcSplitQuantPredTy`: `forall tvs. theta => head`.
pub fn tc_split_quant_pred_ty_chirho(
    type_chirho: TypeChirho,
) -> (Vec<TyVarChirho>, Vec<PredTypeChirho>, PredTypeChirho) {
    let (vars_chirho, rho_chirho) = tc_split_for_all_invis_ty_vars_chirho(type_chirho);
    let (theta_chirho, head_chirho) = split_fun_tys_chirho(rho_chirho);
    (
        vars_chirho,
        theta_chirho
            .iter()
            .map(|pred_chirho| pred_chirho.scaled_thing_chirho)
            .collect(),
        head_chirho,
    )
}

/// The type of an instance's dictionary function, taken apart.
#[derive(Clone, Debug)]
pub struct DFunTypeChirho {
    pub vars_chirho: Vec<TyVarChirho>,
    pub theta_chirho: Vec<PredTypeChirho>,
    pub class_chirho: ClassChirho,
    pub args_chirho: &'static [TypeChirho],
}

/// `tcSplitDFunTy`.
///
/// # Panics
///
/// If the type is not a dictionary function's.
pub fn tc_split_dfun_ty_chirho(type_chirho: TypeChirho) -> DFunTypeChirho {
    let (vars_chirho, theta_chirho, head_chirho) = tc_split_quant_pred_ty_chirho(type_chirho);
    let (class_chirho, args_chirho) = get_class_pred_tys_maybe_chirho(head_chirho)
        .unwrap_or_else(|| panic!("{head_chirho:?} is not an instance head"));
    DFunTypeChirho {
        vars_chirho,
        theta_chirho,
        class_chirho,
        args_chirho,
    }
}

/// `isTyVarClassPred`: a class at variables only.
pub fn is_ty_var_class_pred_chirho(pred_chirho: PredTypeChirho) -> bool {
    get_class_pred_tys_maybe_chirho(pred_chirho)
        .is_some_and(|(_, args_chirho)| args_chirho.iter().copied().all(is_ty_var_ty_chirho))
}

/// `checkValidClsArgs`: without `FlexibleContexts`, every visible argument has a variable at
/// its head.
pub fn check_valid_cls_args_chirho(
    flexible_contexts_chirho: bool,
    class_chirho: ClassChirho,
    args_chirho: &[TypeChirho],
) -> bool {
    flexible_contexts_chirho
        || filter_out_invisible_types_chirho(class_chirho.class_ty_con_chirho(), args_chirho)
            .into_iter()
            .all(has_ty_var_head_chirho)
}

/// `hasTyVarHead`.
pub fn has_ty_var_head_chirho(mut type_chirho: TypeChirho) -> bool {
    while !is_ty_var_ty_chirho(type_chirho) {
        match tc_split_app_ty_maybe_chirho(type_chirho) {
            Some((function_chirho, _)) => type_chirho = function_chirho,
            None => return false,
        }
    }
    true
}

/// `isRigidTy`: no substitution or reduction changes its head.
pub fn is_rigid_ty_chirho(type_chirho: TypeChirho) -> bool {
    if let Some((con_chirho, _)) = tc_split_ty_con_app_maybe_chirho(type_chirho) {
        return con_chirho.is_generative_ty_con_chirho(RoleChirho::NominalChirho);
    }
    tc_split_app_ty_maybe_chirho(type_chirho).is_some()
        || is_for_all_ty_chirho(type_chirho)
        || is_lit_ty_chirho(type_chirho).is_some()
}

// Superclasses.

/// `immSuperClasses`.
pub fn imm_super_classes_chirho(
    class_chirho: ClassChirho,
    args_chirho: &[TypeChirho],
) -> Vec<PredTypeChirho> {
    subst_theta_with_chirho(
        class_chirho.class_ty_vars_chirho(),
        args_chirho,
        class_chirho.class_sc_theta_chirho(),
    )
}

/// `transSuperClasses`: all superclasses, not going through a class twice.
pub fn trans_super_classes_chirho(pred_chirho: PredTypeChirho) -> Vec<PredTypeChirho> {
    fn go_chirho(
        seen_chirho: &mut Vec<NameChirho>,
        pred_chirho: PredTypeChirho,
        out_chirho: &mut Vec<PredTypeChirho>,
    ) {
        let PredChirho::ClassPredChirho(class_chirho, args_chirho) =
            classify_pred_type_chirho(pred_chirho)
        else {
            return;
        };
        if seen_chirho.contains(&class_chirho.name_chirho()) {
            return;
        }
        let depth_chirho = seen_chirho.len();
        if !is_c_tuple_class_chirho(class_chirho) {
            seen_chirho.push(class_chirho.name_chirho());
        }
        for super_chirho in imm_super_classes_chirho(class_chirho, args_chirho) {
            out_chirho.push(super_chirho);
            go_chirho(seen_chirho, super_chirho, out_chirho);
        }
        seen_chirho.truncate(depth_chirho);
    }
    let mut out_chirho = Vec::new();
    go_chirho(&mut Vec::new(), pred_chirho, &mut out_chirho);
    out_chirho
}

/// `mkMinimalBySCs`: without those that follow from another by superclass, or by turning an
/// equality around.
pub fn mk_minimal_by_scs_chirho<T: Clone>(
    get_pred_chirho: impl Fn(&T) -> PredTypeChirho,
    things_chirho: &[T],
) -> Vec<T> {
    let clouds_chirho: Vec<_> = things_chirho
        .iter()
        .map(|thing_chirho| {
            let pred_chirho = get_pred_chirho(thing_chirho);
            let mut cloud_chirho = vec![pred_chirho];
            cloud_chirho.extend(turned_equality_chirho(pred_chirho));
            cloud_chirho.extend(trans_super_classes_chirho(pred_chirho));
            (pred_chirho, cloud_chirho)
        })
        .collect();
    let mut kept_chirho: Vec<usize> = Vec::new();
    for (index_chirho, (pred_chirho, _)) in clouds_chirho.iter().enumerate() {
        let is_reflexive_chirho = get_eq_pred_tys_maybe_chirho(*pred_chirho).is_some_and(
            |(_, left_chirho, right_chirho)| eq_type_chirho(left_chirho, right_chirho),
        );
        let implied_chirho = |other_chirho: usize| {
            clouds_chirho[other_chirho]
                .1
                .iter()
                .any(|known_chirho| eq_type_chirho(*pred_chirho, *known_chirho))
        };
        if !is_reflexive_chirho
            && !(index_chirho + 1..clouds_chirho.len()).any(implied_chirho)
            && !kept_chirho.iter().copied().any(implied_chirho)
        {
            kept_chirho.push(index_chirho);
        }
    }
    kept_chirho
        .into_iter()
        .map(|index_chirho| things_chirho[index_chirho].clone())
        .collect()
}

fn turned_equality_chirho(pred_chirho: PredTypeChirho) -> Option<PredTypeChirho> {
    match classify_pred_type_chirho(pred_chirho) {
        PredChirho::EqPredChirho(rel_chirho, left_chirho, right_chirho) => {
            Some(mk_eq_pred_chirho(rel_chirho, right_chirho, left_chirho))
        }
        PredChirho::ClassPredChirho(class_chirho, args_chirho) => {
            let turned_chirho = match (
                class_chirho.class_ty_con_chirho().key_chirho()?,
                args_chirho,
            ) {
                (
                    TyConKeyChirho::HeqKeyChirho,
                    [
                        left_kind_chirho,
                        right_kind_chirho,
                        left_chirho,
                        right_chirho,
                    ],
                ) => vec![
                    *right_kind_chirho,
                    *left_kind_chirho,
                    *right_chirho,
                    *left_chirho,
                ],
                (TyConKeyChirho::EqKeyChirho, [kind_chirho, left_chirho, right_chirho]) => {
                    vec![*kind_chirho, *right_chirho, *left_chirho]
                }
                _ => return None,
            };
            Some(mk_class_pred_chirho(class_chirho, &turned_chirho))
        }
        _ => None,
    }
}

/// `pickCapturedPreds`: the constraints that a type quantified over the variables needs.
pub fn pick_captured_preds_chirho(
    vars_chirho: &TyVarSetChirho,
    theta_chirho: &[PredTypeChirho],
) -> Vec<PredTypeChirho> {
    theta_chirho
        .iter()
        .copied()
        .filter(|pred_chirho| {
            could_be_ip_like_chirho(*pred_chirho)
                || ty_co_vars_of_type_chirho(*pred_chirho).intersects_chirho(vars_chirho)
        })
        .collect()
}

/// `isImprovementPred`: solving it could tell something about a type.
pub fn is_improvement_pred_chirho(pred_chirho: PredTypeChirho) -> bool {
    match classify_pred_type_chirho(pred_chirho) {
        PredChirho::EqPredChirho(EqRelChirho::NomEqChirho, left_chirho, right_chirho) => {
            !eq_type_chirho(left_chirho, right_chirho)
        }
        PredChirho::EqPredChirho(EqRelChirho::ReprEqChirho, ..)
        | PredChirho::ForAllPredChirho(..) => false,
        PredChirho::ClassPredChirho(class_chirho, _) => {
            !class_chirho.class_fun_deps_chirho().is_empty()
        }
        PredChirho::IrredPredChirho(_) => true,
    }
}

/// `allDistinctTyVars`: the types are variables, no two the same and none of the set.
pub fn all_distinct_ty_vars_chirho(
    avoid_chirho: &TyVarSetChirho,
    types_chirho: &[TypeChirho],
) -> bool {
    let mut seen_chirho = TyVarSetChirho::default();
    types_chirho.iter().all(|type_chirho| {
        get_ty_var_maybe_chirho(*type_chirho).is_some_and(|var_chirho| {
            !avoid_chirho.contains_chirho(var_chirho) && seen_chirho.insert_chirho(var_chirho)
        })
    })
}

/// `CanEqLHS`: what can stand on the left of a solved equality.
#[derive(Clone, Copy, Debug)]
pub enum CanEqLhsChirho {
    TyVarLhsChirho(TyVarChirho),
    /// A type family at exactly as many arguments as it takes.
    TyFamLhsChirho(TyConChirho, &'static [TypeChirho]),
}

impl CanEqLhsChirho {
    /// `canEqLHS_maybe`.
    pub fn new_chirho(type_chirho: TypeChirho) -> Option<Self> {
        match get_ty_var_maybe_chirho(type_chirho) {
            Some(var_chirho) => Some(Self::TyVarLhsChirho(var_chirho)),
            None => Self::new_family_chirho(type_chirho),
        }
    }

    /// `canTyFamEqLHS_maybe`.
    pub fn new_family_chirho(type_chirho: TypeChirho) -> Option<Self> {
        tc_split_ty_con_app_maybe_chirho(type_chirho)
            .filter(|(con_chirho, args_chirho)| {
                con_chirho.is_type_family_ty_con_chirho()
                    && args_chirho.len() == con_chirho.ty_con_arity_chirho()
            })
            .map(|(con_chirho, args_chirho)| Self::TyFamLhsChirho(con_chirho, args_chirho))
    }

    /// `canEqLHSType`.
    pub fn type_chirho(self) -> TypeChirho {
        match self {
            Self::TyVarLhsChirho(var_chirho) => mk_ty_var_ty_chirho(var_chirho),
            Self::TyFamLhsChirho(con_chirho, args_chirho) => {
                mk_ty_con_app_chirho(con_chirho, args_chirho)
            }
        }
    }

    /// `canEqLHSKind`.
    pub fn kind_chirho(self) -> KindChirho {
        match self {
            Self::TyVarLhsChirho(var_chirho) => var_chirho.kind_chirho(),
            Self::TyFamLhsChirho(con_chirho, args_chirho) => {
                pi_result_tys_chirho(con_chirho.ty_con_kind_chirho(), args_chirho)
            }
        }
    }

    /// `eqCanEqLHS`.
    pub fn eq_chirho(self, other_chirho: Self) -> bool {
        match (self, other_chirho) {
            (Self::TyVarLhsChirho(left_chirho), Self::TyVarLhsChirho(right_chirho)) => {
                left_chirho == right_chirho
            }
            (
                Self::TyFamLhsChirho(left_con_chirho, left_chirho),
                Self::TyFamLhsChirho(right_con_chirho, right_chirho),
            ) => tc_eq_ty_con_apps_chirho(
                (left_con_chirho, left_chirho),
                (right_con_chirho, right_chirho),
            ),
            _ => false,
        }
    }
}
