// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! workflow: next-pipeline-chirho/sources-chirho/primitive-interfaces-chirho
//! GHC.Builtin.Types.Prim distinguishes Type, TYPE r and Constraint.
//! Use interned applications for dependent kinds, so normal DAG operations
//! visit their free variables and type equality sees actual representations.

use super::PrimitiveHeadChirho::*;
use super::*;

pub(super) fn binding_chirho(
    scope_chirho: &[(&str, TyChirho)],
    name_chirho: &str,
) -> Result<TyChirho, TcErrorChirho> {
    scope_chirho
        .iter()
        .find_map(|&(key_chirho, ty_chirho)| (key_chirho == name_chirho).then_some(ty_chirho))
        .ok_or_else(|| unsupported_chirho("primitive kind depends on an unavailable binder"))
}

impl TypeArenaChirho {
    // The caller has already checked the built-in head and arguments or
    // will immediately check the completed spine. Never test intermediate
    // applications of a dependent constructor in isolation.
    pub(super) fn spine_chirho(
        &mut self,
        head_chirho: PrimitiveHeadChirho,
        args_chirho: &[TyChirho],
    ) -> Result<TyChirho, TcErrorChirho> {
        let mut ty_chirho = self.primitive_atom_chirho(head_chirho)?;
        for &arg_chirho in args_chirho {
            ty_chirho = self.intern_chirho(TyNodeChirho::AppChirho(ty_chirho, arg_chirho))?;
        }
        Ok(ty_chirho)
    }

    pub(crate) fn primitive_atom_chirho(
        &mut self,
        head_chirho: PrimitiveHeadChirho,
    ) -> Result<TyChirho, TcErrorChirho> {
        self.con_chirho(TyConChirho::PrimitiveChirho(head_chirho))
    }

    pub(super) fn require_kind_chirho(
        &mut self,
        ty_chirho: TyChirho,
        expected_chirho: TyChirho,
    ) -> Result<(), TcErrorChirho> {
        let actual_chirho = self.kind_chirho(ty_chirho)?;
        if self.resolve_chirho(actual_chirho)? == self.resolve_chirho(expected_chirho)? {
            return Ok(());
        }
        // During inference a representation or levity variable inside
        // TYPE can already have been assigned, without rewriting its parent.
        if let Some((left_chirho, right_chirho)) =
            self.representation_equality_chirho(actual_chirho, expected_chirho)?
            && self.replace_chirho(left_chirho, Default::default())?
                == self.replace_chirho(right_chirho, Default::default())?
        {
            return Ok(());
        }
        Err(invalid_kind_chirho())
    }

    fn unary_chirho(
        &self,
        ty_chirho: TyChirho,
        head_chirho: PrimitiveHeadChirho,
    ) -> Result<Option<TyChirho>, TcErrorChirho> {
        let TyNodeChirho::AppChirho(function_chirho, arg_chirho) =
            *self.node_chirho(self.resolve_chirho(ty_chirho)?)?
        else {
            return Ok(None);
        };
        let expected_chirho = TyNodeChirho::ConChirho(TyConChirho::PrimitiveChirho(head_chirho));
        Ok(
            (self.node_chirho(self.resolve_chirho(function_chirho)?)? == &expected_chirho)
                .then_some(arg_chirho),
        )
    }

    /// Type is precisely TYPE (BoxedRep Lifted). Ordinary types and
    /// generated types must agree on this one interned representation.
    pub(crate) fn type_at_chirho(
        &mut self,
        rep_chirho: TyChirho,
    ) -> Result<TyChirho, TcErrorChirho> {
        if self.lifted_rep_chirho(rep_chirho)? {
            return self.con_chirho(TyConChirho::TypeChirho);
        }
        self.spine_chirho(NamedChirho(key_chirho("TYPE")?), &[rep_chirho])
    }

    pub(super) fn lifted_rep_chirho(&self, rep_chirho: TyChirho) -> Result<bool, TcErrorChirho> {
        let Some(levity_chirho) = self.unary_chirho(rep_chirho, BoxedRepChirho)? else {
            return Ok(false);
        };
        Ok(matches!(
            self.node_chirho(self.resolve_chirho(levity_chirho)?)?,
            TyNodeChirho::ConChirho(TyConChirho::PrimitiveChirho(LiftedChirho))
        ))
    }

    /// Extract the representation only if the type can actually be a
    /// function domain, result or tuple field. Kinds and constraints differ.
    pub(crate) fn representation_of_kind_chirho(
        &mut self,
        kind_chirho: TyChirho,
    ) -> Result<TyChirho, TcErrorChirho> {
        let kind_chirho = self.resolve_chirho(kind_chirho)?;
        if matches!(
            self.node_chirho(kind_chirho)?,
            TyNodeChirho::ConChirho(TyConChirho::TypeChirho)
        ) {
            let lifted_chirho = self.primitive_atom_chirho(LiftedChirho)?;
            return self.spine_chirho(BoxedRepChirho, &[lifted_chirho]);
        }
        self.unary_chirho(kind_chirho, NamedChirho(key_chirho("TYPE")?))?
            .ok_or_else(invalid_kind_chirho)
    }

    /// Decompose an equality between two value kinds. No other kind
    /// (notably Constraint, RuntimeRep or a class parameter kind) can
    /// acquire the representation of an ordinary value by default.
    pub(crate) fn representation_equality_chirho(
        &mut self,
        left_chirho: TyChirho,
        right_chirho: TyChirho,
    ) -> Result<Option<(TyChirho, TyChirho)>, TcErrorChirho> {
        for kind_chirho in [left_chirho, right_chirho] {
            let kind_chirho = self.resolve_chirho(kind_chirho)?;
            if !matches!(
                self.node_chirho(kind_chirho)?,
                TyNodeChirho::ConChirho(TyConChirho::TypeChirho)
            ) && self
                .unary_chirho(kind_chirho, NamedChirho(key_chirho("TYPE")?))?
                .is_none()
            {
                return Ok(None);
            }
        }
        Ok(Some((
            self.representation_of_kind_chirho(left_chirho)?,
            self.representation_of_kind_chirho(right_chirho)?,
        )))
    }

    pub(super) fn levity_chirho(&self, rep_chirho: TyChirho) -> Result<TyChirho, TcErrorChirho> {
        self.unary_chirho(rep_chirho, BoxedRepChirho)?
            .ok_or_else(invalid_kind_chirho)
    }

    pub(super) fn binder_kind_chirho(
        &mut self,
        kind_chirho: KindChirho,
        scope_chirho: &[(&str, TyChirho)],
    ) -> Result<TyChirho, TcErrorChirho> {
        match kind_chirho {
            KindChirho::TypeChirho => self.con_chirho(TyConChirho::TypeChirho),
            KindChirho::RuntimeRepChirho => self.primitive_atom_chirho(RuntimeRepChirho),
            KindChirho::LevityChirho => self.primitive_atom_chirho(LevityChirho),
            KindChirho::MultiplicityChirho => self.primitive_atom_chirho(MultiplicityChirho),
            KindChirho::TypeAtChirho(name_chirho) => {
                self.type_at_chirho(binding_chirho(scope_chirho, name_chirho)?)
            }
            KindChirho::BoxedAtChirho(name_chirho) => {
                let var_chirho = binding_chirho(scope_chirho, name_chirho)?;
                let rep_chirho = self.spine_chirho(BoxedRepChirho, &[var_chirho])?;
                self.type_at_chirho(rep_chirho)
            }
            KindChirho::VariableChirho(name_chirho) => binding_chirho(scope_chirho, name_chirho),
            _ => Err(unsupported_chirho("unknown primitive binder kind")),
        }
    }

    pub(super) fn result_kind_chirho(
        &mut self,
        key_chirho: PrimitiveTypeKeyChirho,
    ) -> Result<TyChirho, TcErrorChirho> {
        let rep_chirho = key_chirho.representation_chirho();
        let value_chirho = match rep_chirho.value_chirho() {
            RepresentationChirho::LiftedChirho => return self.con_chirho(TyConChirho::TypeChirho),
            RepresentationChirho::UnliftedBoxChirho => {
                let unlifted_chirho = self.primitive_atom_chirho(UnliftedChirho)?;
                self.spine_chirho(BoxedRepChirho, &[unlifted_chirho])?
            }
            RepresentationChirho::ZeroBitsChirho => {
                self.primitive_atom_chirho(TupleRepChirho(0))?
            }
            shape_chirho if shape_chirho.is_machine_chirho() => {
                self.primitive_atom_chirho(MachineRepChirho(rep_chirho))?
            }
            _ => return Err(unsupported_chirho("unknown primitive representation")),
        };
        self.type_at_chirho(value_chirho)
    }

    fn named_kind_chirho(
        &mut self,
        key_chirho: PrimitiveTypeKeyChirho,
        args_chirho: &[TyChirho],
    ) -> Result<TyChirho, TcErrorChirho> {
        let params_chirho = key_chirho.declaration_chirho().parameters_chirho;
        if args_chirho.len() > params_chirho.len() {
            return Err(invalid_kind_chirho());
        }
        let mut scope_chirho = Vec::with_capacity(args_chirho.len());
        for ((param_chirho, _), &arg_chirho) in params_chirho.iter().zip(args_chirho) {
            let expected_chirho =
                self.binder_kind_chirho(param_chirho.kind_chirho, &scope_chirho)?;
            self.require_kind_chirho(arg_chirho, expected_chirho)?;
            scope_chirho.push((param_chirho.name_chirho, arg_chirho));
        }
        // A partial application can escape as an arrow only when every
        // remaining kind is closed over the arguments already supplied.
        let mut result_chirho = self.result_kind_chirho(key_chirho)?;
        for (param_chirho, _) in params_chirho[args_chirho.len()..].iter().rev() {
            let input_chirho = self.binder_kind_chirho(param_chirho.kind_chirho, &scope_chirho)?;
            result_chirho =
                self.intern_chirho(TyNodeChirho::FunChirho(input_chirho, result_chirho))?;
        }
        Ok(result_chirho)
    }

    pub(crate) fn primitive_kind_chirho(
        &mut self,
        head_chirho: PrimitiveHeadChirho,
        args_chirho: &[TyChirho],
    ) -> Result<TyChirho, TcErrorChirho> {
        match (head_chirho, args_chirho) {
            (NamedChirho(key_chirho), _) => self.named_kind_chirho(key_chirho, args_chirho),
            (RuntimeRepChirho | LevityChirho | MultiplicityChirho, []) => {
                self.con_chirho(TyConChirho::TypeChirho)
            }
            (LiftedChirho | UnliftedChirho, []) => self.primitive_atom_chirho(LevityChirho),
            (BoxedRepChirho, [levity_chirho]) => {
                let kind_chirho = self.primitive_atom_chirho(LevityChirho)?;
                self.require_kind_chirho(*levity_chirho, kind_chirho)?;
                self.primitive_atom_chirho(RuntimeRepChirho)
            }
            (MachineRepChirho(key_chirho), []) => {
                if !key_chirho.value_chirho().is_machine_chirho() {
                    return Err(invalid_kind_chirho());
                }
                self.primitive_atom_chirho(RuntimeRepChirho)
            }
            (TupleRepChirho(n_chirho), _) if args_chirho.len() == usize::from(n_chirho) => {
                let rep_kind_chirho = self.primitive_atom_chirho(RuntimeRepChirho)?;
                for &rep_chirho in args_chirho {
                    self.require_kind_chirho(rep_chirho, rep_kind_chirho)?;
                }
                Ok(rep_kind_chirho)
            }
            (UnboxedTupleChirho(n_chirho), _) if args_chirho.len() == 2 * usize::from(n_chirho) => {
                let (reps_chirho, fields_chirho) = args_chirho.split_at(usize::from(n_chirho));
                let rep_kind_chirho = self.primitive_atom_chirho(RuntimeRepChirho)?;
                for (&rep_chirho, &field_chirho) in reps_chirho.iter().zip(fields_chirho) {
                    self.require_kind_chirho(rep_chirho, rep_kind_chirho)?;
                    let expected_chirho = self.type_at_chirho(rep_chirho)?;
                    self.require_kind_chirho(field_chirho, expected_chirho)?;
                }
                let rep_chirho = self.spine_chirho(TupleRepChirho(n_chirho), reps_chirho)?;
                self.type_at_chirho(rep_chirho)
            }
            (CoercibleChirho, [kind_chirho, a_chirho, b_chirho]) => {
                let type_chirho = self.con_chirho(TyConChirho::TypeChirho)?;
                self.require_kind_chirho(*kind_chirho, type_chirho)?;
                self.require_kind_chirho(*a_chirho, *kind_chirho)?;
                self.require_kind_chirho(*b_chirho, *kind_chirho)?;
                self.con_chirho(TyConChirho::ConstraintChirho)
            }
            _ => Err(invalid_kind_chirho()),
        }
    }
}
