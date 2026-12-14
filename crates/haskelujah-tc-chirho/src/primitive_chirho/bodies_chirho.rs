// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Check signed Haskell bodies over the generated primitive interface.
//! All bindings get their written types before any body is checked. The
//! ordinary expression checker, signature scopes and solver then check the
//! actual applications. This module supplies no executable primitive.
//! workflow: next-pipeline-chirho/sources-chirho/primitive-interfaces-chirho

use super::*;
use crate::ScopeKindChirho;
use crate::primitive_chirho::{
    CheckedPrimitiveChirho, HeaderCheckerChirho, PrimitiveHeadChirho, check_chirho,
};
use haskelujah_hir_chirho::{
    NamespaceChirho, PatternKindChirho, RenamedDeclarationsChirho, UnitIdentityChirho,
};

fn unsupported_chirho(detail_chirho: &'static str) -> TcErrorChirho {
    TcErrorChirho::new_chirho(TcErrorKindChirho::UnsupportedChirho, detail_chirho)
}

/// Type evidence for signed bindings. Import coverage, lowering and execution
/// need stronger evidence, so no CheckedModuleChirho is published here.
#[derive(Debug)]
pub struct CheckedBodiesChirho {
    context_chirho: CheckedModuleChirho,
}

impl CheckedBodiesChirho {
    pub fn bindings_chirho(&self) -> impl ExactSizeIterator<Item = &BindingChirho> {
        self.context_chirho.module_chirho.bindings_chirho.iter()
    }

    pub fn allocation_count_chirho(&self) -> usize {
        self.context_chirho
            .solver_chirho
            .arena_chirho
            .allocation_count_chirho()
    }
}

pub fn check_primitive_bodies_chirho(
    renamed_chirho: RenamedDeclarationsChirho,
    ceiling_chirho: usize,
) -> Result<CheckedBodiesChirho, TcErrorChirho> {
    if renamed_chirho.unit_chirho != UnitIdentityChirho::CompilerChirho
        || !renamed_chirho.dependencies_need_checking_chirho()
        || !renamed_chirho.imports_chirho.is_empty()
        || !renamed_chirho.classes_chirho.is_empty()
        || !renamed_chirho.instances_chirho.is_empty()
        || !renamed_chirho.synonyms_chirho.is_empty()
        || !renamed_chirho.data_chirho.is_empty()
        || !renamed_chirho.primitive_bindings_chirho.is_empty()
        || !renamed_chirho.declared_bodies_chirho.is_empty()
    {
        return Err(unsupported_chirho(
            "expected signed library values with only primitive dependencies",
        ));
    }
    let mut solver_chirho = SolverChirho::new_chirho(ceiling_chirho);
    let mut scopes_chirho = Vec::new();
    for _binding_chirho in &renamed_chirho.bindings_chirho {
        let scope_chirho = solver_chirho.implication_kind_chirho(
            solver_chirho.root_chirho(),
            false,
            ScopeKindChirho::SignatureChirho,
        )?;
        scopes_chirho.push((scope_chirho, solver_chirho.level_chirho(scope_chirho)?));
    }
    let mut signatures_chirho = Vec::new();
    let mut headers_chirho =
        HeaderCheckerChirho::new_chirho(&renamed_chirho, &mut solver_chirho.arena_chirho);
    for (index_chirho, (scope_chirho, level_chirho)) in scopes_chirho.into_iter().enumerate() {
        let scheme_chirho = headers_chirho.binding_at_level_chirho(index_chirho, level_chirho)?;
        signatures_chirho.push((scope_chirho, scheme_chirho));
    }
    let mut checked_chirho = checking_context_chirho(renamed_chirho.hir_chirho, solver_chirho);
    let bindings_chirho = std::mem::take(&mut checked_chirho.module_chirho.bindings_chirho);
    for (binding_chirho, (scope_chirho, scheme_chirho)) in
        bindings_chirho.iter().zip(signatures_chirho)
    {
        let name_chirho = binding_chirho.name_chirho;
        let arena_chirho = &mut checked_chirho.solver_chirho.arena_chirho;
        if arena_chirho.kind_chirho(scheme_chirho.body_chirho)?
            != arena_chirho.con_chirho(TyConChirho::TypeChirho)?
        {
            return Err(TcErrorChirho {
                kind_chirho: TcErrorKindChirho::TypeMismatchChirho,
                message_chirho: "top-level bindings cannot have unlifted types".into(),
                span_chirho: binding_chirho.span_chirho,
            });
        }
        for _slot_chirho in 0..3 + scheme_chirho.quantified_chirho.len() {
            checked_chirho
                .solver_chirho
                .arena_chirho
                .reserve_auxiliary_chirho()?;
        }
        checked_chirho
            .names_chirho
            .insert(name_chirho, scheme_chirho.body_chirho);
        checked_chirho.abstractions_chirho.insert(
            name_chirho,
            AbstractionChirho {
                type_binders_chirho: scheme_chirho.quantified_chirho.clone(),
                dictionary_binders_chirho: Vec::new(),
                scope_chirho,
            },
        );
        if checked_chirho
            .schemes_chirho
            .insert(name_chirho, scheme_chirho)
            .is_some()
        {
            return Err(unsupported_chirho("duplicate signed binding identity"));
        }
    }
    for binding_chirho in &bindings_chirho {
        checked_chirho
            .check_signature_chirho(binding_chirho)
            .and_then(|()| checked_chirho.verify_uses_chirho(&binding_chirho.body_chirho))
            .map_err(|mut error_chirho| {
                if error_chirho.span_chirho == SpanChirho::DUMMY_CHIRHO {
                    error_chirho.span_chirho = binding_chirho.span_chirho;
                }
                error_chirho
            })?;
    }
    checked_chirho.module_chirho.bindings_chirho = bindings_chirho;
    checked_chirho.solver_chirho.solve_chirho()?;
    let arena_chirho = &mut checked_chirho.solver_chirho.arena_chirho;
    // Never choose a layout for an unresolved value. The primitive subset
    // has no defaulting rule or class evidence to rescue an open variable.
    if arena_chirho
        .metas_chirho
        .iter()
        .any(|cell_chirho| cell_chirho.fill_chirho.is_none())
    {
        return Err(unsupported_chirho(
            "a primitive application still needs an instantiation",
        ));
    }
    Ok(CheckedBodiesChirho {
        context_chirho: checked_chirho,
    })
}

fn verify_enum_chirho(
    arena_chirho: &crate::TypeArenaChirho,
    function_chirho: TyChirho,
    applied_chirho: usize,
    span_chirho: SpanChirho,
) -> Result<(), TcErrorChirho> {
    let mismatch_chirho = |reason_chirho: &str| TcErrorChirho {
        kind_chirho: TcErrorKindChirho::TypeMismatchChirho,
        message_chirho: reason_chirho.to_owned(),
        span_chirho,
    };
    if applied_chirho != 1 {
        return Err(mismatch_chirho(
            "tagToEnum# must be applied to one value argument",
        ));
    }
    let TyNodeChirho::FunChirho(_, result_chirho) =
        *arena_chirho.node_chirho(arena_chirho.resolve_chirho(function_chirho)?)?
    else {
        return Err(unsupported_chirho(
            "missing checked tagToEnum# function type",
        ));
    };
    let mut head_chirho = arena_chirho.resolve_chirho(result_chirho)?;
    while let TyNodeChirho::AppChirho(function_chirho, _) =
        *arena_chirho.node_chirho(head_chirho)?
    {
        head_chirho = arena_chirho.resolve_chirho(function_chirho)?;
    }
    match arena_chirho.node_chirho(head_chirho)? {
        TyNodeChirho::ConChirho(TyConChirho::BoolChirho | TyConChirho::OrderingChirho) => Ok(()),
        TyNodeChirho::ConChirho(TyConChirho::DeclaredChirho(_)) => Err(unsupported_chirho(
            "tagToEnum# needs the enumeration's checked constructors",
        )),
        TyNodeChirho::RigidChirho(_) | TyNodeChirho::MetaChirho(_) => Err(mismatch_chirho(
            "tagToEnum# needs a known enumeration result",
        )),
        _ => Err(mismatch_chirho(
            "tagToEnum# result is not an enumeration type",
        )),
    }
}

impl CheckedModuleChirho {
    /// Fixed runtime representations must be established after the value
    /// equations have solved. A zero-bit argument is still an argument.
    fn verify_uses_chirho(&mut self, root_chirho: &ExprChirho) -> Result<(), TcErrorChirho> {
        let mut work_chirho = vec![(root_chirho, 0usize)];
        while let Some((expr_chirho, applied_chirho)) = work_chirho.pop() {
            let arena_chirho = &mut self.solver_chirho.arena_chirho;
            arena_chirho.reserve_auxiliary_chirho()?;
            let value_chirho = *self
                .expressions_chirho
                .get(&expr_chirho.id_chirho)
                .ok_or_else(|| unsupported_chirho("no type at a primitive use"))?;
            let kind_chirho = arena_chirho.kind_chirho(value_chirho)?;
            let rep_chirho = arena_chirho.representation_of_kind_chirho(kind_chirho)?;
            if !arena_chirho
                .free_variables_chirho(&[rep_chirho])?
                .is_empty()
            {
                return Err(unsupported_chirho(
                    "a value needs a fixed runtime representation",
                ));
            }
            match &expr_chirho.kind_chirho {
                ExprKindChirho::AppChirho(fun_chirho, arg_chirho) => {
                    work_chirho.push((arg_chirho.as_ref(), 0));
                    work_chirho.push((fun_chirho.as_ref(), applied_chirho + 1));
                }
                ExprKindChirho::LamChirho(_, body_chirho) => {
                    work_chirho.push((body_chirho.as_ref(), 0))
                }
                ExprKindChirho::MatchChirho(inputs_chirho, arms_chirho) => {
                    work_chirho.extend(
                        arms_chirho
                            .iter()
                            .rev()
                            .map(|arm_chirho| (&arm_chirho.body_chirho, 0)),
                    );
                    work_chirho.extend(
                        inputs_chirho
                            .iter()
                            .rev()
                            .map(|input_chirho| (input_chirho, 0)),
                    );
                }
                ExprKindChirho::VarChirho(name_chirho) => {
                    let info_chirho = self
                        .module_chirho
                        .names_chirho
                        .get(name_chirho.0 as usize)
                        .ok_or_else(|| {
                            unsupported_chirho("missing occurrence in primitive expression")
                        })?;
                    // GHC.Tc.Gen.App, Note [tagToEnum#]. Its scheme alone
                    // would let this primitive manufacture any lifted value.
                    if !info_chirho.local_chirho
                        && info_chirho.occurrence_chirho == "tagToEnum#"
                        && matches!(
                            crate::primitive_chirho::resolve_chirho(&info_chirho.original_chirho()),
                            Some(haskelujah_prim_chirho::ExportChirho::OperationChirho(_))
                        )
                    {
                        verify_enum_chirho(
                            arena_chirho,
                            value_chirho,
                            applied_chirho,
                            expr_chirho.span_chirho,
                        )?;
                    }
                }
                _ => {
                    return Err(unsupported_chirho(
                        "unaccounted expression at a primitive use",
                    ));
                }
            }
        }
        Ok(())
    }

    pub(super) fn fresh_value_chirho(&mut self) -> Result<TyChirho, TcErrorChirho> {
        if !self.module_chirho.dependencies_need_checking_chirho() {
            return self.fresh_chirho();
        }
        let level_chirho = self.solver_chirho.level_chirho(self.scope_chirho)?;
        let arena_chirho = &mut self.solver_chirho.arena_chirho;
        let kind_chirho =
            arena_chirho.primitive_atom_chirho(PrimitiveHeadChirho::RuntimeRepChirho)?;
        let rep_chirho = arena_chirho.fresh_meta_chirho(level_chirho, kind_chirho)?;
        let value_kind_chirho = arena_chirho.type_at_chirho(rep_chirho)?;
        arena_chirho.fresh_meta_chirho(level_chirho, value_kind_chirho)
    }

    pub(super) fn value_arrow_chirho(
        &mut self,
        input_chirho: TyChirho,
        result_chirho: TyChirho,
    ) -> Result<TyChirho, TcErrorChirho> {
        if self.module_chirho.dependencies_need_checking_chirho() {
            self.solver_chirho.arena_chirho.primitive_arrow_chirho(
                None,
                input_chirho,
                result_chirho,
            )
        } else {
            self.solver_chirho
                .arena_chirho
                .function_chirho(input_chirho, result_chirho)
        }
    }

    /// Demand type evidence at the actual reference. In particular an
    /// imported spelling, or the wrapper's own name, never picks a primop.
    pub(super) fn check_dependency_chirho(
        &mut self,
        expression_chirho: &ExprChirho,
    ) -> Result<(), TcErrorChirho> {
        self.solver_chirho.arena_chirho.reserve_auxiliary_chirho()?;
        let id_chirho = match &expression_chirho.kind_chirho {
            ExprKindChirho::VarChirho(id_chirho) => *id_chirho,
            ExprKindChirho::LamChirho(..) | ExprKindChirho::AppChirho(..) => return Ok(()),
            ExprKindChirho::MatchChirho(_, arms_chirho) => {
                for pattern_chirho in arms_chirho
                    .iter()
                    .flat_map(|arm_chirho| &arm_chirho.patterns_chirho)
                {
                    if !matches!(
                        pattern_chirho.kind_chirho,
                        PatternKindChirho::VariableChirho(_) | PatternKindChirho::WildcardChirho
                    ) {
                        return Err(unsupported_chirho(
                            "pattern needs a library constructor account",
                        ));
                    }
                }
                return Ok(());
            }
            _ => {
                return Err(unsupported_chirho(
                    "expression exceeds the checked primitive dependency set",
                ));
            }
        };
        if self.names_chirho.contains_key(&id_chirho)
            || self.schemes_chirho.contains_key(&id_chirho)
        {
            return Ok(());
        }
        let info_chirho = self
            .module_chirho
            .names_chirho
            .get(id_chirho.0 as usize)
            .ok_or_else(|| unsupported_chirho("missing value identity"))?;
        if info_chirho.local_chirho || info_chirho.namespace_chirho != NamespaceChirho::ValueChirho
        {
            return Err(unsupported_chirho("expected a resolved primitive value"));
        }
        let CheckedPrimitiveChirho::ValueChirho { scheme_chirho, .. } = check_chirho(
            &mut self.solver_chirho.arena_chirho,
            &info_chirho.original_chirho(),
        )?
        else {
            return Err(unsupported_chirho("missing primitive scheme"));
        };
        if !scheme_chirho.context_chirho.is_empty() {
            return Err(unsupported_chirho(
                "a constrained primitive needs checked evidence",
            ));
        }
        self.schemes_chirho.insert(id_chirho, scheme_chirho);
        Ok(())
    }
}
