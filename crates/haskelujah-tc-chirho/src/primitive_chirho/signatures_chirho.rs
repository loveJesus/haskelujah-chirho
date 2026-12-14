// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! workflow: next-pipeline-chirho/sources-chirho/primitive-interfaces-chirho
//! Open a generated telescope left to right. Quantified variables are
//! fresh rigid arena nodes. An implicit parameter is still quantified.

use super::kinds_chirho::binding_chirho;
use super::*;

type ScopeChirho = Vec<(&'static str, TyChirho)>;

impl TypeArenaChirho {
    fn bind_primitive_chirho(
        &mut self,
        binders_chirho: impl Iterator<Item = BinderChirho>,
    ) -> Result<ScopeChirho, TcErrorChirho> {
        let mut scope_chirho = Vec::new();
        for binder_chirho in binders_chirho {
            if scope_chirho
                .iter()
                .any(|&(name_chirho, _)| name_chirho == binder_chirho.name_chirho)
            {
                return Err(unsupported_chirho("repeated primitive type binder"));
            }
            self.reserve_auxiliary_chirho()?;
            let kind_chirho = self.binder_kind_chirho(binder_chirho.kind_chirho, &scope_chirho)?;
            let type_chirho = self.con_chirho(TyConChirho::TypeChirho)?;
            self.require_kind_chirho(kind_chirho, type_chirho)?;
            let (_, ty_chirho) = self.fresh_rigid_chirho(0, kind_chirho)?;
            scope_chirho.push((binder_chirho.name_chirho, ty_chirho));
        }
        Ok(scope_chirho)
    }

    pub(super) fn primitive_header_chirho(
        &mut self,
        constructor_chirho: PrimitiveTypeKeyChirho,
    ) -> Result<CheckedPrimitiveChirho, TcErrorChirho> {
        let declaration_chirho = constructor_chirho.declaration_chirho();
        let scope_chirho = self.bind_primitive_chirho(
            declaration_chirho
                .parameters_chirho
                .iter()
                .map(|&(binder_chirho, _)| binder_chirho),
        )?;
        let parameters_chirho = scope_chirho
            .into_iter()
            .map(|(_, ty_chirho)| ty_chirho)
            .collect::<Vec<_>>();
        let head_chirho = PrimitiveHeadChirho::NamedChirho(constructor_chirho);
        let result_kind_chirho = self.primitive_kind_chirho(head_chirho, &parameters_chirho)?;
        let type_chirho = self.con_chirho(TyConChirho::TypeChirho)?;
        self.require_kind_chirho(result_kind_chirho, type_chirho)?;
        Ok(CheckedPrimitiveChirho::TypeChirho {
            constructor_chirho,
            parameters_chirho,
            result_kind_chirho,
        })
    }

    pub(super) fn primitive_signature_chirho(
        &mut self,
        signature_chirho: &'static SignatureChirho,
    ) -> Result<CheckedPrimitiveChirho, TcErrorChirho> {
        let scope_chirho =
            self.bind_primitive_chirho(signature_chirho.binders_chirho.iter().copied())?;
        let mut body_chirho = signature_chirho.ty_chirho;
        let mut context_chirho = Vec::new();
        while let TypeChirho::QualifiedChirho(predicate_chirho, rest_chirho) = body_chirho {
            self.reserve_auxiliary_chirho()?;
            let ty_chirho = self.generated_type_chirho(predicate_chirho, &scope_chirho)?;
            let constraint_chirho = self.con_chirho(TyConChirho::ConstraintChirho)?;
            self.require_kind_chirho(ty_chirho, constraint_chirho)?;
            context_chirho.push(ty_chirho);
            body_chirho = rest_chirho;
        }
        let body_chirho = self.generated_type_chirho(body_chirho, &scope_chirho)?;
        let kind_chirho = self.kind_chirho(body_chirho)?;
        self.representation_of_kind_chirho(kind_chirho)?;
        let scheme_chirho = SchemeChirho {
            quantified_chirho: scope_chirho
                .into_iter()
                .map(|(_, ty_chirho)| ty_chirho)
                .collect(),
            body_chirho,
            context_chirho,
        };
        Ok(CheckedPrimitiveChirho::ValueChirho {
            signature_chirho,
            scheme_chirho,
        })
    }

    // Only the fixed, build-time-validated GHC trees enter this traversal.
    fn generated_type_chirho(
        &mut self,
        ty_chirho: &TypeChirho,
        scope_chirho: &ScopeChirho,
    ) -> Result<TyChirho, TcErrorChirho> {
        self.reserve_auxiliary_chirho()?;
        match ty_chirho {
            TypeChirho::VariableChirho(name_chirho) => binding_chirho(scope_chirho, name_chirho),
            TypeChirho::ApplicationChirho(_, children_chirho)
            | TypeChirho::UnboxedTupleChirho(children_chirho) => {
                let args_chirho = children_chirho
                    .iter()
                    .map(|child_chirho| self.generated_type_chirho(child_chirho, scope_chirho))
                    .collect::<Result<Vec<_>, _>>()?;
                if let TypeChirho::ApplicationChirho(name_chirho, _) = ty_chirho {
                    self.generated_application_chirho(name_chirho, &args_chirho)
                } else {
                    self.unboxed_tuple_chirho(&args_chirho)
                }
            }
            TypeChirho::FunctionChirho {
                multiplicity_chirho,
                domain_chirho,
                range_chirho,
            } => {
                let mult_chirho = multiplicity_chirho
                    .map(|name_chirho| binding_chirho(scope_chirho, name_chirho))
                    .transpose()?;
                let input_chirho = self.generated_type_chirho(domain_chirho, scope_chirho)?;
                let output_chirho = self.generated_type_chirho(range_chirho, scope_chirho)?;
                self.primitive_arrow_chirho(mult_chirho, input_chirho, output_chirho)
            }
            _ => Err(unsupported_chirho("unsupported nested primitive signature")),
        }
    }
}
