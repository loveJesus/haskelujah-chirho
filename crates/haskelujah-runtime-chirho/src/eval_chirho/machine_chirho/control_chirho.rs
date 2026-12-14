// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! The primitives that run closures to WHNF before they finish: `bracket#`,
//! `finally#`, `interact` and `modifyIORef#`/`modifySTRef#`. Each closure runs
//! nested (`nested_chirho`), with the values the primitive needs afterwards
//! kept alive. `bracket#` and `finally#` catch a failure inside, run their
//! release or cleanup, and throw it again as an exception, as before; the
//! step limit alone passes through unchanged, so exhaustion stays a resource
//! stop instead of becoming an exception a handler can catch.
//! workflow: next-pipeline-chirho/interpreter-space-chirho (nested runs)

use super::super::{ClosureChirho, EvalErrorChirho, MachineChirho};
use crate::value_chirho::ValueChirho;

/// The outcome of a nested run for a primitive that catches: a failure
/// becomes its message, and the step limit propagates.
fn caught_chirho(
    result_chirho: Result<ValueChirho, EvalErrorChirho>,
) -> Result<Result<ValueChirho, String>, EvalErrorChirho> {
    match result_chirho {
        Ok(value_chirho) => Ok(Ok(value_chirho)),
        Err(limit_chirho @ EvalErrorChirho::StepLimitChirho { .. }) => Err(limit_chirho),
        Err(EvalErrorChirho::RuntimeErrorChirho(message_chirho)) => Ok(Err(message_chirho)),
        Err(other_chirho) => Ok(Err(other_chirho.to_string())),
    }
}

/// A primitive's argument, or `Int 0` where it is missing.
fn argument_chirho(arguments_chirho: &[ValueChirho], index_chirho: usize) -> ValueChirho {
    arguments_chirho
        .get(index_chirho)
        .cloned()
        .unwrap_or(ValueChirho::IntChirho(0))
}

impl MachineChirho {
    /// Run an IO value: a closure to WHNF in a nested run, any other value as it is.
    fn run_io_value_chirho(
        &mut self,
        action_chirho: ValueChirho,
        kept_chirho: &[ValueChirho],
    ) -> Result<Result<ValueChirho, String>, EvalErrorChirho> {
        match action_chirho {
            ValueChirho::HeapPtrChirho(address_chirho) => {
                caught_chirho(self.run_nested_chirho(Vec::new(), address_chirho, kept_chirho))
            }
            value_chirho => Ok(Ok(value_chirho)),
        }
    }

    /// Apply a function value to an argument in a nested run; any other
    /// value is its own result.
    fn apply_io_value_chirho(
        &mut self,
        function_chirho: ValueChirho,
        argument_chirho: ValueChirho,
        kept_chirho: &[ValueChirho],
    ) -> Result<Result<ValueChirho, String>, EvalErrorChirho> {
        match function_chirho {
            ValueChirho::HeapPtrChirho(address_chirho) => caught_chirho(self.apply_nested_chirho(
                address_chirho,
                argument_chirho,
                kept_chirho,
            )),
            value_chirho => Ok(Ok(value_chirho)),
        }
    }

    /// `bracket# acquire release body :: IO a -> (a -> IO b) -> (a -> IO c) -> IO c`.
    /// Run acquire, then `body r` catching an exception, then `release r`
    /// regardless; throw the body's exception again, or return its result.
    pub(in crate::eval_chirho) fn eval_bracket_chirho(
        &mut self,
        arguments_chirho: &[ValueChirho],
    ) -> Result<ValueChirho, EvalErrorChirho> {
        let acquire_chirho = argument_chirho(arguments_chirho, 0);
        let release_chirho = argument_chirho(arguments_chirho, 1);
        let body_chirho = argument_chirho(arguments_chirho, 2);
        let resource_chirho = self
            .run_io_value_chirho(
                acquire_chirho,
                &[release_chirho.clone(), body_chirho.clone()],
            )?
            .map_err(EvalErrorChirho::RuntimeErrorChirho)?;
        let body_result_chirho = self.apply_io_value_chirho(
            body_chirho,
            resource_chirho.clone(),
            &[release_chirho.clone(), resource_chirho.clone()],
        )?;
        let kept_chirho: Vec<ValueChirho> = body_result_chirho.iter().cloned().collect();
        // The release's own exception is dropped, as before.
        let _ = self.apply_io_value_chirho(release_chirho, resource_chirho, &kept_chirho)?;
        body_result_chirho.map_err(EvalErrorChirho::RuntimeErrorChirho)
    }

    /// `finally# action cleanup :: IO a -> IO b -> IO a`. Run the action
    /// catching an exception, always run the cleanup, then throw the
    /// exception again or return the action's result.
    pub(in crate::eval_chirho) fn eval_finally_chirho(
        &mut self,
        arguments_chirho: &[ValueChirho],
    ) -> Result<ValueChirho, EvalErrorChirho> {
        let action_chirho = argument_chirho(arguments_chirho, 0);
        let cleanup_chirho = argument_chirho(arguments_chirho, 1);
        let action_result_chirho =
            self.run_io_value_chirho(action_chirho, std::slice::from_ref(&cleanup_chirho))?;
        if let ValueChirho::HeapPtrChirho(_) = cleanup_chirho {
            let kept_chirho: Vec<ValueChirho> = action_result_chirho.iter().cloned().collect();
            // The cleanup's own exception is dropped, as before.
            let _ = self.run_io_value_chirho(cleanup_chirho, &kept_chirho)?;
        }
        action_result_chirho.map_err(EvalErrorChirho::RuntimeErrorChirho)
    }

    /// `interact f = getContents >>= putStr . f`: read all input as a list of
    /// characters, apply `f` to it in a nested run and write the result.
    pub(in crate::eval_chirho) fn eval_interact_chirho(
        &mut self,
        arguments_chirho: &[ValueChirho],
    ) -> Result<ValueChirho, EvalErrorChirho> {
        let all_input_chirho: String = self
            .io_input_chirho
            .drain(..)
            .collect::<Vec<_>>()
            .join("\n");
        let Some(function_chirho) = arguments_chirho.first().cloned() else {
            // No function arg: just echo input
            self.io_output_chirho.push_str(&all_input_chirho);
            return Ok(ValueChirho::IntChirho(0));
        };
        let ValueChirho::HeapPtrChirho(function_address_chirho) = function_chirho else {
            // Fallback: just output input directly
            self.io_output_chirho.push_str(&all_input_chirho);
            return Ok(ValueChirho::IntChirho(0));
        };
        // Build a cons-list of Chars from the input string so list functions
        // (reverse, map, etc.) can operate on it.
        let nil_tag_chirho = self.lookup_con_tag_chirho("[]", 0);
        let cons_tag_chirho = self.lookup_con_tag_chirho(":", 1);
        let mut input_address_chirho =
            self.heap_chirho
                .alloc_chirho(ClosureChirho::con_chirho(nil_tag_chirho, "[]", vec![]));
        for character_chirho in all_input_chirho.chars().rev() {
            input_address_chirho = self.heap_chirho.alloc_chirho(ClosureChirho::con_chirho(
                cons_tag_chirho,
                ":",
                vec![
                    ValueChirho::CharChirho(character_chirho),
                    ValueChirho::HeapPtrChirho(input_address_chirho),
                ],
            ));
        }
        let result_chirho = self.apply_nested_chirho(
            function_address_chirho,
            ValueChirho::HeapPtrChirho(input_address_chirho),
            &[],
        )?;
        let output_chirho = match &result_chirho {
            ValueChirho::StringChirho(text_chirho) => text_chirho.clone(),
            ValueChirho::HeapPtrChirho(_) => self.resolve_value_to_string_chirho(&result_chirho)?,
            _ => format!("{:?}", result_chirho),
        };
        self.io_output_chirho.push_str(&output_chirho);
        Ok(ValueChirho::IntChirho(0))
    }

    /// `modifyIORef# ref f` and `modifySTRef# ref f` (both stores are the
    /// IORef map): read the current value, apply `f` in a nested run and
    /// write the result back.
    pub(in crate::eval_chirho) fn eval_modify_ref_chirho(
        &mut self,
        arguments_chirho: &[ValueChirho],
    ) -> Result<ValueChirho, EvalErrorChirho> {
        let reference_chirho = match arguments_chirho.first() {
            Some(ValueChirho::IntChirho(number_chirho)) => *number_chirho as u64,
            _ => return Ok(ValueChirho::IntChirho(0)),
        };
        let current_chirho = self
            .iorefs_chirho
            .get(&reference_chirho)
            .cloned()
            .unwrap_or(ValueChirho::IntChirho(0));
        let new_value_chirho = match argument_chirho(arguments_chirho, 1) {
            ValueChirho::HeapPtrChirho(function_address_chirho) => {
                // Box a literal into a constructor so it can be passed as a HeapPtr arg.
                let argument_chirho = match &current_chirho {
                    ValueChirho::IntChirho(_)
                    | ValueChirho::FloatChirho(_)
                    | ValueChirho::CharChirho(_)
                    | ValueChirho::BoolChirho(_)
                    | ValueChirho::StringChirho(_) => self.heap_argument_chirho(current_chirho),
                    other_chirho => other_chirho.clone(),
                };
                let result_chirho =
                    self.apply_nested_chirho(function_address_chirho, argument_chirho, &[])?;
                // Resolve a HeapPtr result to an unboxed value if possible.
                match &result_chirho {
                    ValueChirho::HeapPtrChirho(_) => self.resolve_heap_value_chirho(&result_chirho),
                    other_chirho => other_chirho.clone(),
                }
            }
            // If f is not a heap closure (identity-like), keep the value unchanged.
            _ => current_chirho,
        };
        self.iorefs_chirho
            .insert(reference_chirho, new_value_chirho);
        Ok(ValueChirho::IntChirho(0))
    }
}
