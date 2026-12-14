// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! What the collector may treat as reachable. The root set is the live
//! stack and registers, the stacks and registers of runs a nested run
//! interrupted, the waiting resume registers, the operands of primitives being
//! evaluated, IORef and TVar contents, and
//! the code roots: the constants the code table names, plus every closure
//! entered while a nested run is active. Code is indexed once per outer run,
//! and a new outer run rebuilds the index, so replaced code and an earlier
//! run's entries do not pin anything. The code table no longer grows during a
//! run (`resume_chirho`), so closures the outer run's own loop enters are not
//! roots once their step is taken.
//! workflow: next-pipeline-chirho/interpreter-space-chirho (the root set)

use std::collections::HashSet;

use super::super::{
    ArgSourceChirho, CodeChirho, EvalErrorChirho, HeapAddrChirho, MachineChirho, ValueChirho,
};
use super::resume_chirho::is_register_pc_chirho;
use crate::gc_chirho::{extract_roots_from_stack_chirho, extract_roots_from_values_chirho};

#[derive(Debug, Default)]
pub(in crate::eval_chirho) struct CodeRootsChirho {
    indexed_chirho: usize,
    depth_chirho: usize,
    addresses_chirho: HashSet<HeapAddrChirho>,
}

impl CodeRootsChirho {
    /// How many runs are active; above 1, a nested run is.
    pub(in crate::eval_chirho) fn depth_chirho(&self) -> usize {
        self.depth_chirho
    }

    /// Keep `address` a root until the outer run ends.
    pub(in crate::eval_chirho) fn pin_chirho(&mut self, address_chirho: HeapAddrChirho) {
        self.addresses_chirho.insert(address_chirho);
    }

    fn refresh_chirho(&mut self, instructions_chirho: &[CodeChirho]) {
        for instruction_chirho in &instructions_chirho[self.indexed_chirho..] {
            self.instruction_chirho(instruction_chirho);
        }
        self.indexed_chirho = instructions_chirho.len();
    }

    fn value_chirho(&mut self, value_chirho: &ValueChirho) {
        if let ValueChirho::HeapPtrChirho(address_chirho) = value_chirho {
            self.addresses_chirho.insert(*address_chirho);
        }
    }

    fn source_chirho(&mut self, source_chirho: &ArgSourceChirho) {
        match source_chirho {
            ArgSourceChirho::StaticChirho(value_chirho) => self.value_chirho(value_chirho),
            ArgSourceChirho::ThunkCodeChirho {
                captures_chirho, ..
            } => {
                self.sources_chirho(captures_chirho);
            }
            ArgSourceChirho::ArgRegChirho(_) => {}
        }
    }

    fn sources_chirho(&mut self, sources_chirho: &[ArgSourceChirho]) {
        for source_chirho in sources_chirho {
            self.source_chirho(source_chirho);
        }
    }

    fn instruction_chirho(&mut self, instruction_chirho: &CodeChirho) {
        match instruction_chirho {
            CodeChirho::EnterChirho(address_chirho) => {
                self.addresses_chirho.insert(*address_chirho);
            }
            CodeChirho::AppChirho {
                fun_chirho,
                args_chirho,
            } => {
                self.addresses_chirho.insert(*fun_chirho);
                self.sources_chirho(args_chirho);
            }
            CodeChirho::CaseChirho {
                scrutinee_chirho, ..
            } => {
                self.source_chirho(scrutinee_chirho);
            }
            CodeChirho::CaseLitChirho {
                scrutinee_chirho,
                alts_chirho,
                ..
            } => {
                self.source_chirho(scrutinee_chirho);
                for (value_chirho, _) in alts_chirho {
                    self.value_chirho(value_chirho);
                }
            }
            CodeChirho::ConAppChirho { fields_chirho, .. } => {
                for value_chirho in fields_chirho {
                    self.value_chirho(value_chirho);
                }
            }
            CodeChirho::LitChirho(value_chirho) => self.value_chirho(value_chirho),
            CodeChirho::PrimChirho { args_chirho, .. }
            | CodeChirho::AppFromArgChirho {
                arg_sources_chirho: args_chirho,
                ..
            }
            | CodeChirho::ConAppFromArgChirho {
                fields_chirho: args_chirho,
                ..
            }
            | CodeChirho::AllocFunChirho {
                captures_chirho: args_chirho,
                ..
            }
            | CodeChirho::StoreAllocFunChirho {
                captures_chirho: args_chirho,
                ..
            }
            | CodeChirho::StoreAllocThunkChirho {
                captures_chirho: args_chirho,
                ..
            } => {
                self.sources_chirho(args_chirho);
            }
            CodeChirho::LetChirho {
                closures_chirho, ..
            } => {
                for closure_chirho in closures_chirho {
                    for value_chirho in &closure_chirho.payload_chirho {
                        self.value_chirho(value_chirho);
                    }
                }
            }
            CodeChirho::ForceChirho { thunk_chirho } => {
                for value_chirho in &thunk_chirho.payload_chirho {
                    self.value_chirho(value_chirho);
                }
            }
            CodeChirho::StoreAllocRecGroupChirho {
                bindings_chirho, ..
            } => {
                for binding_chirho in bindings_chirho {
                    self.sources_chirho(&binding_chirho.captures_chirho);
                }
            }
            CodeChirho::ArgChirho { .. } => {}
        }
    }
}

impl MachineChirho {
    /// Run a code entry to WHNF. Nested evaluator calls share this run's code
    /// roots; a later outer invocation may replace its public code table.
    pub fn run_chirho(&mut self, entry_chirho: u32) -> Result<ValueChirho, EvalErrorChirho> {
        if self.code_roots_chirho.depth_chirho == 0 {
            self.code_roots_chirho.indexed_chirho = 0;
            self.code_roots_chirho.addresses_chirho.clear();
            // A resume left by an earlier run that stopped (the step limit
            // falls between a resume and its step) belongs to no run now.
            if !is_register_pc_chirho(entry_chirho) {
                self.resume_chirho.clear_chirho();
            }
        }
        self.code_roots_chirho.depth_chirho += 1;
        let result_chirho = self.run_loop_chirho(entry_chirho);
        self.code_roots_chirho.depth_chirho -= 1;
        result_chirho
    }

    fn collect_roots_chirho(&self) -> Vec<HeapAddrChirho> {
        let mut roots_chirho = extract_roots_from_stack_chirho(self.stack_chirho.frames_chirho());
        roots_chirho.extend(self.code_roots_chirho.addresses_chirho.iter().copied());
        roots_chirho.extend(extract_roots_from_values_chirho(&self.arg_regs_chirho));
        for suspended_chirho in &self.suspended_chirho {
            roots_chirho.extend(suspended_chirho.roots_chirho());
        }
        roots_chirho.extend(self.resume_chirho.roots_chirho());
        roots_chirho.extend_from_slice(&self.operand_roots_chirho);
        roots_chirho.extend(extract_roots_from_values_chirho(
            &self.iorefs_chirho.values().cloned().collect::<Vec<_>>(),
        ));
        roots_chirho.extend(extract_roots_from_values_chirho(
            &self.tvars_chirho.values().cloned().collect::<Vec<_>>(),
        ));
        roots_chirho
    }

    /// Run garbage collection if the allocation threshold has been reached.
    /// Extracts roots from the stack, argument registers and allocations not
    /// yet published into either. Collection is a safepoint, not part of alloc.
    pub(in crate::eval_chirho) fn maybe_gc_chirho(
        &mut self,
        pending_roots_chirho: &[HeapAddrChirho],
    ) {
        if !self.gc_state_chirho.notify_alloc_chirho() {
            return;
        }
        self.code_roots_chirho
            .refresh_chirho(&self.code_table_chirho);
        let mut roots_chirho = self.collect_roots_chirho();
        roots_chirho.extend_from_slice(pending_roots_chirho);
        let stats_chirho = self
            .gc_state_chirho
            .collect_chirho(&mut self.heap_chirho, &roots_chirho);
        self.last_gc_stats_chirho = Some(stats_chirho);
    }
}
