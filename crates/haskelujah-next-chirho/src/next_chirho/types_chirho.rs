// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Temporary adapter into Core's existing type data. No legacy inference/unification is called.
//! The aggregate output ceiling also bounds expansion of the interned DAG into the old tree.
//! workflow: next-pipeline-chirho/check-and-elaborate-chirho

use super::{NextErrorChirho, NextErrorKindChirho};
use haskelujah_hir_chirho::NameIdChirho;
use haskelujah_tc_chirho::{CheckedModuleChirho, TyChirho, TyConChirho, TyNodeChirho};
use haskelujah_typing_chirho::ty_chirho::{TyChirho as CoreTypeChirho, TyVarChirho};

pub(super) struct CoreTypesChirho<'checked_chirho> {
    pub(super) checked_chirho: &'checked_chirho CheckedModuleChirho,
    remaining_chirho: usize,
}

impl<'checked_chirho> CoreTypesChirho<'checked_chirho> {
    pub(super) fn reserve_term_chirho(&mut self) -> Result<(), NextErrorChirho> {
        if self.remaining_chirho == 0 {
            return Err(NextErrorChirho::new_chirho(
                NextErrorKindChirho::ResourceChirho,
                "next Core allocation ceiling exhausted",
            ));
        }
        self.remaining_chirho -= 1;
        Ok(())
    }

    pub(super) fn constructor_key_chirho(&self, name_chirho: NameIdChirho) -> String {
        let info_chirho = &self.checked_chirho.module_chirho.names_chirho[name_chirho.0 as usize];
        match info_chirho.wired_chirho {
            Some(haskelujah_hir_chirho::WiredNameChirho::TrueChirho) => "True".into(),
            Some(haskelujah_hir_chirho::WiredNameChirho::FalseChirho) => "False".into(),
            Some(haskelujah_hir_chirho::WiredNameChirho::LessChirho) => "LT".into(),
            Some(haskelujah_hir_chirho::WiredNameChirho::EqualChirho) => "EQ".into(),
            Some(haskelujah_hir_chirho::WiredNameChirho::GreaterChirho) => "GT".into(),
            Some(haskelujah_hir_chirho::WiredNameChirho::ConsChirho) => ":".into(),
            _ => info_chirho.original_chirho().link_key_chirho("constructor"),
        }
    }

    pub(super) fn copy_chirho(
        &mut self,
        ty_chirho: &CoreTypeChirho,
    ) -> Result<CoreTypeChirho, NextErrorChirho> {
        let mut work_chirho = vec![ty_chirho];
        while let Some(ty_chirho) = work_chirho.pop() {
            self.reserve_term_chirho()?;
            match ty_chirho {
                CoreTypeChirho::FunChirho(arg_chirho, result_chirho, _)
                | CoreTypeChirho::AppChirho(arg_chirho, result_chirho) => {
                    work_chirho.extend([arg_chirho.as_ref(), result_chirho.as_ref()])
                }
                CoreTypeChirho::TupleChirho(items_chirho) => work_chirho.extend(items_chirho),
                CoreTypeChirho::ForallChirho {
                    vars_chirho,
                    body_chirho,
                } => {
                    for _variable_chirho in vars_chirho {
                        self.reserve_term_chirho()?;
                    }
                    work_chirho.push(body_chirho);
                }
                CoreTypeChirho::ConChirho(_) | CoreTypeChirho::VarChirho(_) => {}
                _ => {
                    return Err(NextErrorChirho::new_chirho(
                        NextErrorKindChirho::InvalidChirho,
                        "unproduced type form at the next Core boundary",
                    ));
                }
            }
        }
        Ok(ty_chirho.clone())
    }

    pub(super) fn new_chirho(checked_chirho: &'checked_chirho CheckedModuleChirho) -> Self {
        Self {
            checked_chirho,
            remaining_chirho: 1 << 20,
        }
    }

    pub(super) fn convert_chirho(
        &mut self,
        ty_chirho: TyChirho,
    ) -> Result<CoreTypeChirho, NextErrorChirho> {
        self.walk_chirho(ty_chirho, 0)
    }

    pub(super) fn quantified_chirho(
        &self,
        name_chirho: NameIdChirho,
    ) -> Result<Vec<TyVarChirho>, NextErrorChirho> {
        let mut variables_chirho = Vec::new();
        if let Some(scheme_chirho) = self.checked_chirho.schemes_chirho.get(&name_chirho) {
            let arena_chirho = &self.checked_chirho.solver_chirho.arena_chirho;
            for ty_chirho in &scheme_chirho.quantified_chirho {
                variables_chirho.push(TyVarChirho(arena_chirho.variable_id_chirho(*ty_chirho)?));
            }
        }
        Ok(variables_chirho)
    }

    pub(super) fn binding_type_chirho(
        &mut self,
        name_chirho: NameIdChirho,
        body_chirho: TyChirho,
    ) -> Result<CoreTypeChirho, NextErrorChirho> {
        let mut body_chirho = self.convert_chirho(body_chirho)?;
        let context_chirho = self
            .checked_chirho
            .schemes_chirho
            .get(&name_chirho)
            .map(|scheme_chirho| scheme_chirho.context_chirho.clone())
            .unwrap_or_default();
        for predicate_chirho in context_chirho.into_iter().rev() {
            let dictionary_chirho = self.convert_chirho(predicate_chirho)?;
            body_chirho = CoreTypeChirho::fun_chirho(dictionary_chirho, body_chirho);
        }
        let variables_chirho = self.quantified_chirho(name_chirho)?;
        Ok(if variables_chirho.is_empty() {
            body_chirho
        } else {
            CoreTypeChirho::ForallChirho {
                vars_chirho: variables_chirho,
                body_chirho: Box::new(body_chirho),
            }
        })
    }

    fn walk_chirho(
        &mut self,
        ty_chirho: TyChirho,
        depth_chirho: usize,
    ) -> Result<CoreTypeChirho, NextErrorChirho> {
        if self.remaining_chirho == 0 || depth_chirho > 256 {
            return Err(NextErrorChirho::new_chirho(
                NextErrorKindChirho::ResourceChirho,
                "next Core type-tree adapter allocation/depth ceiling exhausted",
            ));
        }
        self.remaining_chirho -= 1;
        let arena_chirho = &self.checked_chirho.solver_chirho.arena_chirho;
        let ty_chirho = arena_chirho.resolve_chirho(ty_chirho)?;
        Ok(match arena_chirho.node_chirho(ty_chirho)? {
            TyNodeChirho::ConChirho(con_chirho) => CoreTypeChirho::ConChirho(
                match con_chirho {
                    TyConChirho::BoolChirho => "Bool",
                    TyConChirho::OrderingChirho => "Ordering",
                    TyConChirho::CharChirho => "Char",
                    TyConChirho::IntChirho => "Int",
                    TyConChirho::IntegerChirho => {
                        "%next:compiler:GHC.Internal.Bignum.Integer:Integer"
                    }
                    TyConChirho::ListChirho => "[]",
                    TyConChirho::IOChirho => "%next:io-type-constructor-chirho",
                    TyConChirho::AnyChirho => "%next:zonked-any:TypeChirho",
                    TyConChirho::DeclaredChirho(name_chirho) => {
                        let info_chirho =
                            &self.checked_chirho.module_chirho.names_chirho[name_chirho.0 as usize];
                        return Ok(CoreTypeChirho::ConChirho(
                            info_chirho.original_chirho().link_key_chirho("type"),
                        ));
                    }
                    TyConChirho::ClassChirho(name_chirho) => {
                        let info_chirho =
                            &self.checked_chirho.module_chirho.names_chirho[name_chirho.0 as usize];
                        return Ok(CoreTypeChirho::ConChirho(
                            info_chirho
                                .original_chirho()
                                .link_key_chirho("dictionary-type"),
                        ));
                    }
                    TyConChirho::PrimitiveChirho(_) => {
                        return Err(NextErrorChirho::new_chirho(
                            NextErrorKindChirho::UnsupportedChirho,
                            "primitive representation has no checked Core lowering",
                        ));
                    }
                    TyConChirho::TypeChirho | TyConChirho::ConstraintChirho => {
                        return Err(NextErrorChirho::new_chirho(
                            NextErrorKindChirho::InvalidChirho,
                            "a kind was used as a runtime value type",
                        ));
                    }
                }
                .into(),
            ),
            TyNodeChirho::MetaChirho(_) | TyNodeChirho::RigidChirho(_) => {
                CoreTypeChirho::VarChirho(TyVarChirho(arena_chirho.variable_id_chirho(ty_chirho)?))
            }
            TyNodeChirho::FunChirho(argument_chirho, result_chirho) => CoreTypeChirho::fun_chirho(
                self.walk_chirho(*argument_chirho, depth_chirho + 1)?,
                self.walk_chirho(*result_chirho, depth_chirho + 1)?,
            ),
            TyNodeChirho::AppChirho(function_chirho, argument_chirho) => {
                if matches!(
                    arena_chirho.node_chirho(arena_chirho.resolve_chirho(*function_chirho)?)?,
                    TyNodeChirho::ConChirho(TyConChirho::IOChirho)
                ) {
                    self.reserve_term_chirho()?;
                    self.reserve_term_chirho()?;
                    CoreTypeChirho::fun_chirho(
                        super::io_chirho::world_type_chirho(),
                        super::io_chirho::result_type_chirho(
                            self.walk_chirho(*argument_chirho, depth_chirho + 1)?,
                        ),
                    )
                } else {
                    CoreTypeChirho::AppChirho(
                        Box::new(self.walk_chirho(*function_chirho, depth_chirho + 1)?),
                        Box::new(self.walk_chirho(*argument_chirho, depth_chirho + 1)?),
                    )
                }
            }
            TyNodeChirho::TupleChirho(items_chirho) => CoreTypeChirho::TupleChirho(
                items_chirho
                    .iter()
                    .map(|item_chirho| self.walk_chirho(*item_chirho, depth_chirho + 1))
                    .collect::<Result<_, _>>()?,
            ),
            TyNodeChirho::ForallChirho {
                binder_chirho,
                body_chirho,
            } => {
                let variable_chirho = arena_chirho.interned_rigid_chirho(*binder_chirho)?;
                let variable_chirho =
                    TyVarChirho(arena_chirho.variable_id_chirho(variable_chirho)?);
                CoreTypeChirho::ForallChirho {
                    vars_chirho: vec![variable_chirho],
                    body_chirho: Box::new(self.walk_chirho(*body_chirho, depth_chirho + 1)?),
                }
            }
        })
    }
}
