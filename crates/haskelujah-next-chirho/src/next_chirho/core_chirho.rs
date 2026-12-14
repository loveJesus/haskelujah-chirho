// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Direct, identity-preserving HIR elaboration. Never run the legacy desugarer or dictionary pass.
//! workflow: next-pipeline-chirho/check-and-elaborate-chirho

use haskelujah_core_chirho::{
    AltConChirho, BinderChirho, CoreAltChirho, CoreBindingChirho, CoreExprChirho, CoreIdChirho,
    CoreLitChirho, CoreModuleChirho, InlineAnnotationChirho,
};
use haskelujah_hir_chirho::{
    BindingChirho, ExprChirho, ExprKindChirho, NameIdChirho, WiredNameChirho,
};
use haskelujah_tc_chirho::{CheckedModuleChirho, EvVarChirho, WrapStepChirho};
use std::collections::HashMap;

use super::{NextErrorChirho, NextErrorKindChirho, types_chirho::CoreTypesChirho};

#[path = "classes_chirho.rs"]
mod classes_chirho;
#[path = "library_chirho/backend_chirho/io_core_chirho.rs"]
mod io_bodies_chirho;
#[path = "library_chirho/backend_chirho/io_completion_chirho.rs"]
mod io_completion_chirho;
#[path = "patterns_chirho.rs"]
mod patterns_chirho;
#[path = "library_chirho/backend_chirho/core_chirho.rs"]
mod primitive_bodies_chirho;

struct ElaboratorChirho<'checked_chirho> {
    types_chirho: CoreTypesChirho<'checked_chirho>,
    next_id_chirho: u32,
    depth_left_chirho: usize,
    evidence_scopes_chirho: Vec<HashMap<EvVarChirho, CoreIdChirho>>,
}

impl ElaboratorChirho<'_> {
    fn binder_chirho(
        &mut self,
        name_chirho: NameIdChirho,
    ) -> Result<BinderChirho, NextErrorChirho> {
        let checked_chirho = self.types_chirho.checked_chirho;
        let info_chirho = checked_chirho
            .module_chirho
            .names_chirho
            .get(name_chirho.0 as usize)
            .ok_or_else(|| {
                NextErrorChirho::new_chirho(
                    NextErrorKindChirho::InvalidChirho,
                    "invalid HIR binder",
                )
            })?;
        let ty_chirho = *checked_chirho
            .names_chirho
            .get(&name_chirho)
            .ok_or_else(|| {
                NextErrorChirho::new_chirho(
                    NextErrorKindChirho::InvalidChirho,
                    "untyped HIR binder",
                )
            })?;
        Ok(BinderChirho {
            id_chirho: CoreIdChirho(name_chirho.0),
            name_chirho: info_chirho.occurrence_chirho.clone(),
            ty_chirho: self
                .types_chirho
                .binding_type_chirho(name_chirho, ty_chirho)?,
            span_chirho: info_chirho.span_chirho,
        })
    }

    fn binding_body_chirho(
        &mut self,
        binding_chirho: &BindingChirho,
    ) -> Result<CoreExprChirho, NextErrorChirho> {
        self.abstract_binding_chirho(binding_chirho)
    }

    fn expression_chirho(
        &mut self,
        expression_chirho: &ExprChirho,
    ) -> Result<CoreExprChirho, NextErrorChirho> {
        let cost_chirho = self.expansion_depth_chirho(expression_chirho)?;
        if cost_chirho > self.depth_left_chirho {
            return Err(NextErrorChirho::new_chirho(
                NextErrorKindChirho::ResourceChirho,
                "next Core expression depth ceiling exhausted",
            ));
        }
        self.depth_left_chirho -= cost_chirho;
        let result_chirho = self.expression_body_chirho(expression_chirho);
        self.depth_left_chirho += cost_chirho;
        result_chirho
    }

    // Ordinary conditionals and source-pattern equality consume the checked
    // Bool result identically. The two branches remain lazy.
    fn bool_branch_chirho(
        &mut self,
        condition_chirho: &ExprChirho,
        yes_chirho: CoreExprChirho,
        no_chirho: CoreExprChirho,
        result_chirho: haskelujah_typing_chirho::ty_chirho::TyChirho,
    ) -> Result<CoreExprChirho, NextErrorChirho> {
        let checked_chirho = self.types_chirho.checked_chirho;
        let condition_type_chirho = self
            .types_chirho
            .convert_chirho(checked_chirho.expressions_chirho[&condition_chirho.id_chirho])?;
        Ok(CoreExprChirho::CaseChirho {
            scrutinee_chirho: Box::new(self.expression_chirho(condition_chirho)?),
            bind_chirho: self
                .fresh_binder_chirho(condition_type_chirho, condition_chirho.span_chirho)?,
            result_ty_chirho: result_chirho,
            alts_chirho: vec![
                CoreAltChirho {
                    con_chirho: AltConChirho::DataConChirho("True".into()),
                    binders_chirho: Vec::new(),
                    rhs_chirho: yes_chirho,
                },
                CoreAltChirho {
                    con_chirho: AltConChirho::DataConChirho("False".into()),
                    binders_chirho: Vec::new(),
                    rhs_chirho: no_chirho,
                },
            ],
        })
    }

    fn expression_body_chirho(
        &mut self,
        expression_chirho: &ExprChirho,
    ) -> Result<CoreExprChirho, NextErrorChirho> {
        Ok(match &expression_chirho.kind_chirho {
            ExprKindChirho::DeclaredBodyChirho(_) => {
                return Err(NextErrorChirho::new_chirho(
                    NextErrorKindChirho::UnsupportedChirho,
                    "declared body is outside a manifest instance-method root",
                ));
            }
            ExprKindChirho::VarChirho(name_chirho) => {
                let info_chirho = &self.types_chirho.checked_chirho.module_chirho.names_chirho
                    [name_chirho.0 as usize];
                let mut reference_chirho = match info_chirho.wired_chirho {
                    Some(WiredNameChirho::ConsChirho) => {
                        self.constructor_chirho(*name_chirho)?.rhs_chirho
                    }
                    Some(
                        WiredNameChirho::TrueChirho
                        | WiredNameChirho::FalseChirho
                        | WiredNameChirho::LessChirho
                        | WiredNameChirho::EqualChirho
                        | WiredNameChirho::GreaterChirho,
                    ) => CoreExprChirho::ConAppChirho {
                        con_name_chirho: info_chirho.occurrence_chirho.clone(),
                        args_chirho: vec![],
                    },
                    _ => CoreExprChirho::VarChirho(CoreIdChirho(name_chirho.0)),
                };
                let checked_chirho = self.types_chirho.checked_chirho;
                if let Some(steps_chirho) = checked_chirho
                    .wrappers_chirho
                    .get(&expression_chirho.id_chirho)
                {
                    for step_chirho in steps_chirho {
                        self.types_chirho.reserve_term_chirho()?;
                        reference_chirho = match step_chirho {
                            WrapStepChirho::TypeChirho(argument_chirho) => {
                                CoreExprChirho::TyAppChirho {
                                    expr_chirho: Box::new(reference_chirho),
                                    ty_chirho: self
                                        .types_chirho
                                        .convert_chirho(*argument_chirho)?,
                                }
                            }
                            WrapStepChirho::EvidenceChirho(evidence_chirho) => {
                                CoreExprChirho::AppChirho {
                                    fun_chirho: Box::new(reference_chirho),
                                    arg_chirho: Box::new(
                                        self.evidence_variable_chirho(*evidence_chirho)?,
                                    ),
                                }
                            }
                        };
                    }
                }
                reference_chirho
            }
            ExprKindChirho::IntegerChirho(source_chirho) => {
                for _byte_chirho in source_chirho.bytes() {
                    self.types_chirho.reserve_term_chirho()?;
                }
                CoreExprChirho::PrimOpChirho {
                    name_chirho: haskelujah_core_chirho::expr_chirho::INTEGER_LITERAL_PRIMOP_CHIRHO
                        .into(),
                    args_chirho: vec![CoreExprChirho::LitChirho(CoreLitChirho::StringChirho(
                        source_chirho.clone(),
                    ))],
                }
            }
            ExprKindChirho::CharChirho(value_chirho) => {
                CoreExprChirho::LitChirho(CoreLitChirho::CharChirho(*value_chirho))
            }
            ExprKindChirho::StringChirho(value_chirho) => {
                CoreExprChirho::LitChirho(CoreLitChirho::StringChirho(value_chirho.clone()))
            }
            ExprKindChirho::AppChirho(function_chirho, argument_chirho) => {
                CoreExprChirho::AppChirho {
                    fun_chirho: Box::new(self.expression_chirho(function_chirho)?),
                    arg_chirho: Box::new(self.expression_chirho(argument_chirho)?),
                }
            }
            ExprKindChirho::LamChirho(parameters_chirho, body_chirho) => {
                let mut body_chirho = self.expression_chirho(body_chirho)?;
                for parameter_chirho in parameters_chirho.iter().rev() {
                    body_chirho = CoreExprChirho::LamChirho {
                        binder_chirho: self.binder_chirho(*parameter_chirho)?,
                        body_chirho: Box::new(body_chirho),
                    };
                }
                body_chirho
            }
            ExprKindChirho::LetChirho(bindings_chirho, body_chirho) => CoreExprChirho::LetChirho {
                rec_chirho: true,
                binds_chirho: bindings_chirho
                    .iter()
                    .map(|binding_chirho| {
                        Ok((
                            self.binder_chirho(binding_chirho.name_chirho)?,
                            self.binding_body_chirho(binding_chirho)?,
                        ))
                    })
                    .collect::<Result<_, NextErrorChirho>>()?,
                body_chirho: Box::new(self.expression_chirho(body_chirho)?),
            },
            ExprKindChirho::IfChirho(condition_chirho, then_chirho, else_chirho) => {
                let result_chirho = self.types_chirho.checked_chirho.expressions_chirho
                    [&expression_chirho.id_chirho];
                let result_chirho = self.types_chirho.convert_chirho(result_chirho)?;
                let yes_chirho = self.expression_chirho(then_chirho)?;
                let no_chirho = self.expression_chirho(else_chirho)?;
                self.bool_branch_chirho(condition_chirho, yes_chirho, no_chirho, result_chirho)?
            }
            ExprKindChirho::AnnChirho(body_chirho, _) => self.expression_chirho(body_chirho)?,
            ExprKindChirho::MatchChirho(inputs_chirho, arms_chirho) => {
                self.match_chirho(expression_chirho, inputs_chirho, arms_chirho)?
            }
            ExprKindChirho::ListChirho(items_chirho) => {
                let mut tail_chirho = CoreExprChirho::ConAppChirho {
                    con_name_chirho: "[]".into(),
                    args_chirho: vec![],
                };
                for item_chirho in items_chirho.iter().rev() {
                    tail_chirho = CoreExprChirho::ConAppChirho {
                        con_name_chirho: ":".into(),
                        args_chirho: vec![self.expression_chirho(item_chirho)?, tail_chirho],
                    };
                }
                tail_chirho
            }
            ExprKindChirho::TupleChirho(items_chirho) => CoreExprChirho::ConAppChirho {
                con_name_chirho: format!("({})", ",".repeat(items_chirho.len().saturating_sub(1))),
                args_chirho: items_chirho
                    .iter()
                    .map(|item_chirho| self.expression_chirho(item_chirho))
                    .collect::<Result<_, _>>()?,
            },
        })
    }
}

pub(super) fn elaborate_chirho(
    checked_chirho: &CheckedModuleChirho,
) -> Result<CoreModuleChirho, NextErrorChirho> {
    let mut elaborator_chirho = ElaboratorChirho {
        types_chirho: CoreTypesChirho::new_chirho(checked_chirho),
        depth_left_chirho: 256,
        evidence_scopes_chirho: Vec::new(),
        next_id_chirho: u32::try_from(checked_chirho.module_chirho.names_chirho.len()).map_err(
            |_| {
                NextErrorChirho::new_chirho(NextErrorKindChirho::ResourceChirho, "Core ID overflow")
            },
        )?,
    };
    let mut bindings_chirho = Vec::new();
    for declaration_chirho in &checked_chirho.module_chirho.primitive_bindings_chirho {
        bindings_chirho.push(elaborator_chirho.primitive_binding_chirho(declaration_chirho)?);
    }
    for declaration_chirho in &checked_chirho.module_chirho.data_chirho {
        for constructor_chirho in &declaration_chirho.constructors_chirho {
            bindings_chirho
                .push(elaborator_chirho.constructor_chirho(constructor_chirho.name_chirho)?);
        }
    }
    for class_chirho in &checked_chirho.module_chirho.classes_chirho {
        bindings_chirho.extend(elaborator_chirho.class_selectors_chirho(class_chirho.name_chirho)?);
    }
    for instance_chirho in &checked_chirho.module_chirho.instances_chirho {
        bindings_chirho.push(elaborator_chirho.instance_dictionary_chirho(instance_chirho)?);
    }
    for binding_chirho in &checked_chirho.module_chirho.bindings_chirho {
        bindings_chirho.push(CoreBindingChirho {
            binder_chirho: elaborator_chirho.binder_chirho(binding_chirho.name_chirho)?,
            rhs_chirho: elaborator_chirho.binding_body_chirho(binding_chirho)?,
            is_rec_chirho: true,
            inline_chirho: InlineAnnotationChirho::NoneChirho,
        });
    }
    let names_chirho = checked_chirho
        .module_chirho
        .names_chirho
        .iter()
        .enumerate()
        .map(|(index_chirho, info_chirho)| {
            (
                CoreIdChirho(index_chirho as u32),
                info_chirho.occurrence_chirho.clone(),
            )
        })
        .collect();
    Ok(CoreModuleChirho {
        name_chirho: checked_chirho.module_chirho.module_chirho.clone(),
        bindings_chirho,
        names_chirho,
        specialize_pragmas_chirho: HashMap::new(),
        foreign_exports_chirho: Vec::new(),
        provenance_chirho: Default::default(),
    })
}
