// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! workflow: next-pipeline-chirho/sources-chirho/primitive-interfaces-chirho
//! Reconstruct invisible arguments of a compiler type application. The
//! generated syntax contains the source-visible operands; the type arena
//! stores every operand, in GHC's own binder order.

use super::PrimitiveHeadChirho::*;
use super::*;

impl TypeArenaChirho {
    /// Apply a primitive type constructor to the required arguments of a
    /// saturated use. The key must already have been resolved by identity.
    pub fn primitive_application_chirho(
        &mut self,
        key_chirho: PrimitiveTypeKeyChirho,
        visible_chirho: &[TyChirho],
    ) -> Result<TyChirho, TcErrorChirho> {
        let declaration_chirho = key_chirho.declaration_chirho();
        let params_chirho = declaration_chirho.parameters_chirho;
        let mut args_chirho = vec![None; params_chirho.len()];
        let mut inputs_chirho = visible_chirho.iter();
        for (index_chirho, (binder_chirho, _)) in params_chirho.iter().enumerate() {
            match binder_chirho.visibility_chirho {
                VisibilityChirho::RequiredChirho => (),
                VisibilityChirho::SpecifiedChirho | VisibilityChirho::InferredChirho => continue,
                _ => return Err(unsupported_chirho("unknown primitive binder visibility")),
            }
            let &arg_chirho = inputs_chirho.next().ok_or_else(invalid_kind_chirho)?;
            args_chirho[index_chirho] = Some(arg_chirho);
            let (name_chirho, inferred_chirho) = match binder_chirho.kind_chirho {
                KindChirho::TypeAtChirho(name_chirho) => {
                    let kind_chirho = self.kind_chirho(arg_chirho)?;
                    (
                        name_chirho,
                        self.representation_of_kind_chirho(kind_chirho)?,
                    )
                }
                KindChirho::BoxedAtChirho(name_chirho) => {
                    let kind_chirho = self.kind_chirho(arg_chirho)?;
                    let rep_chirho = self.representation_of_kind_chirho(kind_chirho)?;
                    (name_chirho, self.levity_chirho(rep_chirho)?)
                }
                KindChirho::VariableChirho(name_chirho) => {
                    (name_chirho, self.kind_chirho(arg_chirho)?)
                }
                _ => continue,
            };
            let slot_chirho = params_chirho[..index_chirho]
                .iter()
                .position(|(prior_chirho, _)| prior_chirho.name_chirho == name_chirho)
                .ok_or_else(|| unsupported_chirho("invisible argument has no prior binder"))?;
            if let Some(prior_chirho) = args_chirho[slot_chirho]
                && self.resolve_chirho(prior_chirho)? != self.resolve_chirho(inferred_chirho)?
            {
                return Err(invalid_kind_chirho());
            }
            args_chirho[slot_chirho] = Some(inferred_chirho);
        }
        if inputs_chirho.next().is_some() {
            return Err(invalid_kind_chirho());
        }
        let args_chirho = args_chirho
            .into_iter()
            .collect::<Option<Vec<_>>>()
            .ok_or_else(|| unsupported_chirho("undetermined primitive type argument"))?;
        // Checking the whole telescope again is essential: e.g. MutableArray#
        // has a lifted state parameter even if the element's levity is unknown.
        let head_chirho = NamedChirho(key_chirho);
        self.primitive_kind_chirho(head_chirho, &args_chirho)?;
        if let [rep_chirho] = args_chirho.as_slice()
            && matches!(declaration_chirho.name_chirho, "TYPE" | "CONSTRAINT")
            && self.lifted_rep_chirho(*rep_chirho)?
        {
            return self.con_chirho(if declaration_chirho.name_chirho == "TYPE" {
                TyConChirho::TypeChirho
            } else {
                TyConChirho::ConstraintChirho
            });
        }
        self.spine_chirho(head_chirho, &args_chirho)
    }

    /// A primitive domain/result may be TYPE r. This is separate from
    /// admitting source bindings or executable code over unlifted values.
    pub(crate) fn primitive_arrow_chirho(
        &mut self,
        mult_chirho: Option<TyChirho>,
        domain_chirho: TyChirho,
        range_chirho: TyChirho,
    ) -> Result<TyChirho, TcErrorChirho> {
        if let Some(multiplicity_chirho) = mult_chirho {
            return self.primitive_application_chirho(
                key_chirho("FUN")?,
                &[multiplicity_chirho, domain_chirho, range_chirho],
            );
        }
        for ty_chirho in [domain_chirho, range_chirho] {
            let kind_chirho = self.kind_chirho(ty_chirho)?;
            self.representation_of_kind_chirho(kind_chirho)?;
        }
        self.intern_chirho(TyNodeChirho::FunChirho(domain_chirho, range_chirho))
    }

    pub fn unboxed_tuple_chirho(
        &mut self,
        fields_chirho: &[TyChirho],
    ) -> Result<TyChirho, TcErrorChirho> {
        let width_chirho = u8::try_from(fields_chirho.len()).map_err(|_| {
            unsupported_chirho("unboxed tuple arity outside the checked representation")
        })?;
        let mut args_chirho = Vec::with_capacity(2 * fields_chirho.len());
        for &field_chirho in fields_chirho {
            let kind_chirho = self.kind_chirho(field_chirho)?;
            args_chirho.push(self.representation_of_kind_chirho(kind_chirho)?);
        }
        args_chirho.extend_from_slice(fields_chirho);
        let head_chirho = UnboxedTupleChirho(width_chirho);
        self.primitive_kind_chirho(head_chirho, &args_chirho)?;
        self.spine_chirho(head_chirho, &args_chirho)
    }

    pub(super) fn generated_application_chirho(
        &mut self,
        name_chirho: &str,
        args_chirho: &[TyChirho],
    ) -> Result<TyChirho, TcErrorChirho> {
        // The only non-Prim dependency in GHC.Builtin.Types.Prim and
        // GHC.Types.Id.Make's exported signatures is the wired Coercible
        // constraint of ghc-internal:GHC.Internal.Types. It carries a hidden k.
        if let ("Coercible", [a_chirho, b_chirho]) = (name_chirho, args_chirho) {
            let kind_chirho = self.kind_chirho(*a_chirho)?;
            let operands_chirho = [kind_chirho, *a_chirho, *b_chirho];
            self.primitive_kind_chirho(CoercibleChirho, &operands_chirho)?;
            return self.spine_chirho(CoercibleChirho, &operands_chirho);
        }
        self.primitive_application_chirho(key_chirho(name_chirho)?, args_chirho)
    }
}
