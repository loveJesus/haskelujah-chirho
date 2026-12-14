// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Evaluation nested inside a primitive. A primitive that needs a closure in
//! WHNF before it can finish (bracket, finally, interact, modifyIORef and
//! modifySTRef, and the helpers that force or apply a value for a primitive)
//! runs it on a fresh stack. The stack and registers it interrupted wait in
//! the machine as suspended roots, with the values the primitive still needs
//! afterwards, and come back on every outcome: an error inside still reaches
//! the enclosing handler, and nothing the interrupted run holds is collected
//! meanwhile. A primitive's operands are roots while it runs, since its
//! operand frame is gone by then. The primitive helpers keep heap addresses in
//! Rust locals across nested runs, so every closure entered while a nested run
//! is active stays a root until the outer run ends, as every entered closure
//! used to.
//! workflow: next-pipeline-chirho/interpreter-space-chirho (nested runs)

use super::super::{EvalErrorChirho, InfoTagChirho, MachineChirho, PrimOpKindChirho};
use super::ResumeChirho;
use crate::gc_chirho::{extract_roots_from_stack_chirho, extract_roots_from_values_chirho};
use crate::stack_chirho::{FrameChirho, StackChirho};
use crate::value_chirho::{HeapAddrChirho, ValueChirho};

/// A run that a nested run interrupted.
#[derive(Debug)]
pub(in crate::eval_chirho) struct SuspendedChirho {
    stack_chirho: StackChirho,
    arg_regs_chirho: Vec<ValueChirho>,
    resume_chirho: ResumeChirho,
    kept_chirho: Vec<ValueChirho>,
}

impl SuspendedChirho {
    /// The heap addresses the interrupted run still holds.
    pub(in crate::eval_chirho) fn roots_chirho(&self) -> Vec<HeapAddrChirho> {
        let mut roots_chirho = extract_roots_from_stack_chirho(self.stack_chirho.frames_chirho());
        roots_chirho.extend(extract_roots_from_values_chirho(&self.arg_regs_chirho));
        roots_chirho.extend(self.resume_chirho.roots_chirho());
        roots_chirho.extend(extract_roots_from_values_chirho(&self.kept_chirho));
        roots_chirho
    }
}

impl MachineChirho {
    /// Evaluate a primitive operation on the collected arguments, keeping its
    /// heap operands alive while it runs: a nested run inside may collect.
    pub(in crate::eval_chirho) fn eval_prim_chirho(
        &mut self,
        op_chirho: PrimOpKindChirho,
        args_chirho: &[ValueChirho],
    ) -> Result<ValueChirho, EvalErrorChirho> {
        let mark_chirho = self.operand_roots_chirho.len();
        for arg_chirho in args_chirho {
            if let ValueChirho::HeapPtrChirho(address_chirho) = arg_chirho {
                self.operand_roots_chirho.push(*address_chirho);
            }
        }
        let result_chirho = self.dispatch_prim_chirho(op_chirho, args_chirho);
        self.operand_roots_chirho.truncate(mark_chirho);
        result_chirho
    }

    /// Evaluate the closure at `address` to WHNF on a fresh stack holding
    /// `frames`, keeping `kept` alive meanwhile.
    pub(in crate::eval_chirho) fn run_nested_chirho(
        &mut self,
        frames_chirho: Vec<FrameChirho>,
        address_chirho: HeapAddrChirho,
        kept_chirho: &[ValueChirho],
    ) -> Result<ValueChirho, EvalErrorChirho> {
        let stack_chirho = std::mem::replace(&mut self.stack_chirho, StackChirho::new_chirho());
        let arg_regs_chirho = std::mem::take(&mut self.arg_regs_chirho);
        let resume_chirho = std::mem::take(&mut self.resume_chirho);
        self.suspended_chirho.push(SuspendedChirho {
            stack_chirho,
            arg_regs_chirho,
            resume_chirho,
            kept_chirho: kept_chirho.to_vec(),
        });
        for frame_chirho in frames_chirho {
            self.stack_chirho.push_chirho(frame_chirho);
        }
        if self.code_roots_chirho.depth_chirho() > 0 {
            self.code_roots_chirho.pin_chirho(address_chirho);
        }
        let entry_chirho = self.emit_enter_chirho(address_chirho);
        let result_chirho = self.run_chirho(entry_chirho);
        let suspended_chirho = self
            .suspended_chirho
            .pop()
            .expect("a nested run restores what it suspended");
        self.stack_chirho = suspended_chirho.stack_chirho;
        self.arg_regs_chirho = suspended_chirho.arg_regs_chirho;
        self.resume_chirho = suspended_chirho.resume_chirho;
        result_chirho
    }

    /// Apply the closure at `function` to `argument` in a nested run.
    pub(in crate::eval_chirho) fn apply_nested_chirho(
        &mut self,
        function_chirho: HeapAddrChirho,
        argument_chirho: ValueChirho,
        kept_chirho: &[ValueChirho],
    ) -> Result<ValueChirho, EvalErrorChirho> {
        self.run_nested_chirho(
            vec![FrameChirho::ApplyChirho {
                args_chirho: vec![argument_chirho],
            }],
            function_chirho,
            kept_chirho,
        )
    }

    /// Force a heap address to WHNF by entering it if it's a thunk, in a
    /// nested run, so it can be called from within primop handlers without
    /// disrupting evaluation. A failure travels the caller's own continuation
    /// and catch frames.
    /// workflow: stg-forcing-core-chirho
    pub(in crate::eval_chirho) fn force_addr_to_whnf_chirho(
        &mut self,
        addr_chirho: HeapAddrChirho,
    ) -> Result<HeapAddrChirho, EvalErrorChirho> {
        let resolved_chirho = self.heap_chirho.follow_ind_chirho(addr_chirho);
        let tag_chirho = self
            .heap_chirho
            .read_chirho(resolved_chirho)
            .info_chirho
            .tag_chirho;
        match tag_chirho {
            InfoTagChirho::ConChirho => Ok(resolved_chirho),
            InfoTagChirho::ThunkChirho | InfoTagChirho::PapChirho | InfoTagChirho::FunChirho => {
                self.run_nested_chirho(Vec::new(), resolved_chirho, &[])?;
                Ok(self.heap_chirho.follow_ind_chirho(addr_chirho))
            }
            InfoTagChirho::IndChirho => {
                // Indirections should have been resolved by follow_ind_chirho above.
                // If we still see one, follow it again.
                Ok(self.heap_chirho.follow_ind_chirho(resolved_chirho))
            }
            InfoTagChirho::BlackholeChirho => Err(EvalErrorChirho::BlackholeChirho {
                addr_chirho: resolved_chirho,
            }),
        }
    }

    /// Apply a function value (heap closure) to a single argument in a nested
    /// run, and unbox the result if it is a heap pointer to a primitive.
    pub(in crate::eval_chirho) fn apply_fn_to_value_chirho(
        &mut self,
        fun_val_chirho: ValueChirho,
        arg_val_chirho: ValueChirho,
    ) -> Result<ValueChirho, EvalErrorChirho> {
        let fun_addr_chirho = match fun_val_chirho {
            ValueChirho::HeapPtrChirho(a_chirho) => a_chirho,
            // Non-closure (identity-like) — return the arg
            _ => return Ok(arg_val_chirho),
        };
        let arg_for_stack_chirho = self.heap_argument_chirho(arg_val_chirho);
        let result_val_chirho =
            self.apply_nested_chirho(fun_addr_chirho, arg_for_stack_chirho, &[])?;
        Ok(self.force_to_prim_chirho(result_val_chirho))
    }

    /// An argument a nested application can pass on its stack: a heap
    /// pointer as it is, any other value boxed into a fresh closure.
    pub(in crate::eval_chirho) fn heap_argument_chirho(
        &mut self,
        value_chirho: ValueChirho,
    ) -> ValueChirho {
        match value_chirho {
            ValueChirho::HeapPtrChirho(_) => value_chirho,
            other_chirho => {
                let boxed_chirho = self.box_literal_chirho(&other_chirho);
                ValueChirho::HeapPtrChirho(self.heap_chirho.alloc_chirho(boxed_chirho))
            }
        }
    }
}
