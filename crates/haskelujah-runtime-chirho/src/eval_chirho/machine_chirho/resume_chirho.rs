// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Resuming the run loop at a closure or a value that is not in the static
//! code: a scrutinee, a function being applied, a handler, a `try#` result.
//! The machine used to append an `EnterChirho` or `LitChirho` instruction for
//! each such step, so its code table grew by about one entry for every two
//! steps and the collector kept every entered closure as a code root. Two
//! registers read at reserved code indexes take their place: the code table
//! keeps the size the lowering gave it, and a waiting address is a root only
//! until the next step takes it. A resume still costs the one step its
//! appended instruction did, so step counts and exhaustion are unchanged.
//! workflow: next-pipeline-chirho/interpreter-space-chirho (resuming the loop)

use super::super::{CodeChirho, EvalErrorChirho, MachineChirho};
use crate::value_chirho::{HeapAddrChirho, ValueChirho};

/// The code index whose step enters the address in the enter register.
const ENTER_REGISTER_PC_CHIRHO: u32 = u32::MAX;
/// The code index whose step returns the value in the return register.
const RETURN_REGISTER_PC_CHIRHO: u32 = u32::MAX - 1;

/// Whether `pc` is one of the reserved register indexes.
pub(in crate::eval_chirho) fn is_register_pc_chirho(pc_chirho: u32) -> bool {
    pc_chirho == ENTER_REGISTER_PC_CHIRHO || pc_chirho == RETURN_REGISTER_PC_CHIRHO
}

/// At most one resume waits at a time: it is taken by the very next step.
#[derive(Debug, Default)]
pub(in crate::eval_chirho) struct ResumeChirho {
    enter_chirho: Option<HeapAddrChirho>,
    return_chirho: Option<ValueChirho>,
}

impl ResumeChirho {
    /// Drop a resume whose run stopped before taking it.
    pub(in crate::eval_chirho) fn clear_chirho(&mut self) {
        *self = Self::default();
    }

    /// The heap addresses waiting in the registers.
    pub(in crate::eval_chirho) fn roots_chirho(&self) -> impl Iterator<Item = HeapAddrChirho> {
        let returned_chirho = match &self.return_chirho {
            Some(ValueChirho::HeapPtrChirho(address_chirho)) => Some(*address_chirho),
            _ => None,
        };
        self.enter_chirho.into_iter().chain(returned_chirho)
    }

    fn is_empty_chirho(&self) -> bool {
        self.enter_chirho.is_none() && self.return_chirho.is_none()
    }
}

impl MachineChirho {
    /// Resume at `address`: the step at the returned code index enters it.
    /// While a nested run is active the address also stays a root until the
    /// outer run ends, as every entered closure used to (`nested_chirho`).
    pub(in crate::eval_chirho) fn emit_enter_chirho(
        &mut self,
        address_chirho: HeapAddrChirho,
    ) -> u32 {
        debug_assert!(
            self.resume_chirho.is_empty_chirho(),
            "a resume is already waiting"
        );
        if self.code_roots_chirho.depth_chirho() > 1 {
            self.code_roots_chirho.pin_chirho(address_chirho);
        }
        self.resume_chirho.enter_chirho = Some(address_chirho);
        ENTER_REGISTER_PC_CHIRHO
    }

    /// Resume with `value`: the step at the returned code index returns it.
    pub(in crate::eval_chirho) fn emit_lit_code_chirho(
        &mut self,
        value_chirho: ValueChirho,
    ) -> u32 {
        debug_assert!(
            self.resume_chirho.is_empty_chirho(),
            "a resume is already waiting"
        );
        if let (true, ValueChirho::HeapPtrChirho(address_chirho)) =
            (self.code_roots_chirho.depth_chirho() > 1, &value_chirho)
        {
            self.code_roots_chirho.pin_chirho(*address_chirho);
        }
        self.resume_chirho.return_chirho = Some(value_chirho);
        RETURN_REGISTER_PC_CHIRHO
    }

    /// The instruction at `pc`. A register index takes its waiting resume.
    pub(in crate::eval_chirho) fn fetch_chirho(
        &mut self,
        pc_chirho: u32,
    ) -> Result<CodeChirho, EvalErrorChirho> {
        let fetched_chirho = match pc_chirho {
            ENTER_REGISTER_PC_CHIRHO => self
                .resume_chirho
                .enter_chirho
                .take()
                .map(CodeChirho::EnterChirho),
            RETURN_REGISTER_PC_CHIRHO => self
                .resume_chirho
                .return_chirho
                .take()
                .map(CodeChirho::LitChirho),
            _ => self.code_table_chirho.get(pc_chirho as usize).cloned(),
        };
        fetched_chirho.ok_or_else(|| EvalErrorChirho::TypeErrorChirho {
            message_chirho: format!("code index {pc_chirho} holds no instruction"),
        })
    }
}
