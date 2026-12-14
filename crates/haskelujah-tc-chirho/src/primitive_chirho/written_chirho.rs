// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Check a written Haskell signature over the resolved primitive interface.
//! No correspondence between a function's name and a primop is assumed.
//! workflow: next-pipeline-chirho/sources-chirho/primitive-interfaces-chirho

use super::*;
use haskelujah_hir_chirho::{
    NameIdChirho, RenamedDeclarationsChirho, SurfaceSignatureChirho, SurfaceTypeChirho,
};
use std::collections::HashMap;

/// The import cache and name ids belong to one module. All its signatures
/// and the dependencies they read share one allocation budget.
pub struct HeaderCheckerChirho<'module_chirho> {
    module_chirho: &'module_chirho RenamedDeclarationsChirho,
    constructors_chirho: HashMap<NameIdChirho, PrimitiveTypeKeyChirho>,
    arena_chirho: &'module_chirho mut TypeArenaChirho,
}

impl<'module_chirho> HeaderCheckerChirho<'module_chirho> {
    pub fn new_chirho(
        module_chirho: &'module_chirho RenamedDeclarationsChirho,
        arena_chirho: &'module_chirho mut TypeArenaChirho,
    ) -> Self {
        Self {
            module_chirho,
            constructors_chirho: HashMap::new(),
            arena_chirho,
        }
    }

    /// A header is a type for comparison. Body checking, instance search
    /// and evidence for execution are separate steps.
    pub fn binding_chirho(&mut self, index_chirho: usize) -> Result<SchemeChirho, TcErrorChirho> {
        self.binding_at_level_chirho(index_chirho, 0)
    }

    pub(crate) fn binding_at_level_chirho(
        &mut self,
        index_chirho: usize,
        level_chirho: u32,
    ) -> Result<SchemeChirho, TcErrorChirho> {
        let binding_chirho = self
            .module_chirho
            .bindings_chirho
            .get(index_chirho)
            .ok_or_else(|| unsupported_chirho("missing renamed declaration"))?;
        let signature_chirho = binding_chirho.signature_chirho.as_ref().ok_or_else(|| {
            unsupported_chirho("a binding without a written type needs inference")
        })?;
        self.signature_chirho(signature_chirho, level_chirho)
    }

    fn signature_chirho(
        &mut self,
        signature_chirho: &SurfaceSignatureChirho,
        level_chirho: u32,
    ) -> Result<SchemeChirho, TcErrorChirho> {
        if !signature_chirho.context_chirho.is_empty() {
            return Err(unsupported_chirho(
                "a qualified signature needs its class headers",
            ));
        }
        // Haskell2010 defaults the residual kinds of unapplied variables
        // to Type. A PolyKinds module may instead generalize over a kind.
        if self.module_chirho.ghc2021_chirho && !signature_chirho.binders_chirho.is_empty() {
            return Err(unsupported_chirho(
                "kind generalization in a library signature",
            ));
        }
        let mut parameters_chirho = HashMap::new();
        let mut quantified_chirho = Vec::new();
        let type_chirho = self.arena_chirho.con_chirho(TyConChirho::TypeChirho)?;
        for &binder_chirho in &signature_chirho.binders_chirho {
            let Some(info_chirho) = self
                .module_chirho
                .names_chirho
                .get(binder_chirho.0 as usize)
            else {
                return Err(unsupported_chirho("unresolved written binder"));
            };
            if !info_chirho.local_chirho
                || info_chirho.namespace_chirho != NamespaceChirho::TypeChirho
            {
                return Err(unsupported_chirho(
                    "a written binder must be a local type name",
                ));
            }
            self.arena_chirho.reserve_auxiliary_chirho()?;
            let (_, variable_chirho) = self
                .arena_chirho
                .fresh_rigid_chirho(level_chirho, type_chirho)?;
            if parameters_chirho
                .insert(binder_chirho, variable_chirho)
                .is_some()
            {
                return Err(unsupported_chirho("duplicate written binder"));
            }
            quantified_chirho.push(variable_chirho);
        }
        let checked_chirho = self
            .surface_chirho(&signature_chirho.body_chirho, &parameters_chirho, 0)
            .and_then(|body_chirho| {
                let kind_chirho = self.arena_chirho.kind_chirho(body_chirho)?;
                self.arena_chirho
                    .representation_of_kind_chirho(kind_chirho)?;
                Ok(body_chirho)
            });
        let body_chirho = checked_chirho.map_err(|error_chirho| {
            if error_chirho.kind_chirho == TcErrorKindChirho::KindMismatchChirho
                && !parameters_chirho.is_empty()
            {
                // A required higher kind might have constrained a provisional binder.
                unsupported_chirho("signature needs non-default binder kind inference")
            } else {
                error_chirho
            }
        })?;
        Ok(SchemeChirho {
            quantified_chirho,
            context_chirho: Vec::new(),
            body_chirho,
        })
    }

    fn constructor_chirho(
        &mut self,
        id_chirho: NameIdChirho,
    ) -> Result<PrimitiveTypeKeyChirho, TcErrorChirho> {
        if let Some(&key_chirho) = self.constructors_chirho.get(&id_chirho) {
            return Ok(key_chirho);
        }
        let info_chirho = self
            .module_chirho
            .names_chirho
            .get(id_chirho.0 as usize)
            .ok_or_else(|| unsupported_chirho("unresolved signature type"))?;
        if info_chirho.local_chirho || info_chirho.namespace_chirho != NamespaceChirho::TypeChirho {
            return Err(unsupported_chirho("expected a resolved type constructor"));
        }
        let CheckedPrimitiveChirho::TypeChirho {
            constructor_chirho, ..
        } = check_chirho(self.arena_chirho, &info_chirho.original_chirho())?
        else {
            return Err(unsupported_chirho(
                "primitive name has no type constructor header",
            ));
        };
        self.arena_chirho.reserve_auxiliary_chirho()?;
        self.constructors_chirho
            .insert(id_chirho, constructor_chirho);
        Ok(constructor_chirho)
    }

    fn surface_chirho(
        &mut self,
        surface_chirho: &SurfaceTypeChirho,
        parameters_chirho: &HashMap<NameIdChirho, TyChirho>,
        depth_chirho: usize,
    ) -> Result<TyChirho, TcErrorChirho> {
        if depth_chirho >= 128 {
            return Err(TcErrorChirho::new_chirho(
                TcErrorKindChirho::ResourceChirho,
                "signature checking depth exhausted",
            ));
        }
        self.arena_chirho.reserve_auxiliary_chirho()?;
        match surface_chirho {
            SurfaceTypeChirho::VariableChirho(name_chirho) => parameters_chirho
                .get(name_chirho)
                .copied()
                .ok_or_else(|| unsupported_chirho("unbound type in signature")),
            SurfaceTypeChirho::FunChirho(input_chirho, output_chirho) => {
                let input_chirho =
                    self.surface_chirho(input_chirho, parameters_chirho, depth_chirho + 1)?;
                let output_chirho =
                    self.surface_chirho(output_chirho, parameters_chirho, depth_chirho + 1)?;
                self.arena_chirho
                    .primitive_arrow_chirho(None, input_chirho, output_chirho)
            }
            SurfaceTypeChirho::UnboxedTupleChirho(fields_chirho) => {
                let fields_chirho = fields_chirho
                    .iter()
                    .map(|field_chirho| {
                        self.surface_chirho(field_chirho, parameters_chirho, depth_chirho + 1)
                    })
                    .collect::<Result<Vec<_>, _>>()?;
                self.arena_chirho.unboxed_tuple_chirho(&fields_chirho)
            }
            SurfaceTypeChirho::DeclaredChirho(_) | SurfaceTypeChirho::AppChirho(_, _) => {
                let mut head_chirho = surface_chirho;
                let mut args_chirho = Vec::new();
                while let SurfaceTypeChirho::AppChirho(fun_chirho, arg_chirho) = head_chirho {
                    self.arena_chirho.reserve_auxiliary_chirho()?;
                    args_chirho.push(arg_chirho.as_ref());
                    head_chirho = fun_chirho;
                }
                let SurfaceTypeChirho::DeclaredChirho(name_chirho) = head_chirho else {
                    return Err(unsupported_chirho(
                        "higher-kinded application in a library signature",
                    ));
                };
                let constructor_chirho = self.constructor_chirho(*name_chirho)?;
                let visible_chirho = args_chirho
                    .into_iter()
                    .rev()
                    .map(|arg_chirho| {
                        self.surface_chirho(arg_chirho, parameters_chirho, depth_chirho + 1)
                    })
                    .collect::<Result<Vec<_>, _>>()?;
                self.arena_chirho
                    .primitive_application_chirho(constructor_chirho, &visible_chirho)
            }
            _ => Err(unsupported_chirho(
                "signature needs a non-primitive library header",
            )),
        }
    }
}
