// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! The machine with collection at every allocation: continuations survive,
//! a shared thunk is evaluated once, discarded work leaves nothing behind,
//! the code table keeps its size, and a nested run keeps what it interrupted
//! and gives a failure back to the run it interrupted.

use super::super::{
    ArgSourceChirho, ClosureChirho, CodeChirho, CodePtrChirho, DataConTagChirho, EvalErrorChirho,
    InfoTagChirho, MachineChirho, PrimOpKindChirho,
};
use crate::gc_chirho::GcConfigChirho;
use crate::value_chirho::{HeapAddrChirho, ValueChirho};

/// Collect at every allocation, whatever the heap size.
const EVERY_ALLOCATION_CHIRHO: GcConfigChirho = GcConfigChirho {
    alloc_threshold_chirho: 1,
    min_heap_size_chirho: 0,
};

/// A stressed machine; its code is set once the closures it names exist.
fn stressed_chirho() -> MachineChirho {
    MachineChirho::new_chirho(Vec::new()).with_gc_config_chirho(EVERY_ALLOCATION_CHIRHO)
}

fn boxed_int_chirho(machine_chirho: &mut MachineChirho, value_chirho: i64) -> HeapAddrChirho {
    machine_chirho
        .heap_chirho
        .alloc_chirho(ClosureChirho::con_chirho(
            DataConTagChirho(0),
            "I#",
            vec![ValueChirho::IntChirho(value_chirho)],
        ))
}

fn thunk_chirho(machine_chirho: &mut MachineChirho, entry_chirho: u32) -> HeapAddrChirho {
    machine_chirho
        .heap_chirho
        .alloc_chirho(ClosureChirho::thunk_chirho(
            CodePtrChirho(entry_chirho),
            "thunkChirho",
            vec![],
        ))
}

fn function_chirho(machine_chirho: &mut MachineChirho, entry_chirho: u32) -> HeapAddrChirho {
    machine_chirho
        .heap_chirho
        .alloc_chirho(ClosureChirho::fun_chirho(
            1,
            CodePtrChirho(entry_chirho),
            "functionChirho",
            vec![],
        ))
}

fn pointer_chirho(address_chirho: HeapAddrChirho) -> ArgSourceChirho {
    ArgSourceChirho::StaticChirho(ValueChirho::HeapPtrChirho(address_chirho))
}

fn int_chirho(value_chirho: i64) -> ArgSourceChirho {
    ArgSourceChirho::StaticChirho(ValueChirho::IntChirho(value_chirho))
}

/// `case scrutinee of _ -> next`.
fn case_chirho(scrutinee_chirho: ArgSourceChirho, next_chirho: u32) -> CodeChirho {
    CodeChirho::CaseChirho {
        scrutinee_chirho,
        alts_chirho: vec![],
        default_chirho: Some(next_chirho),
    }
}

/// Allocate a throwaway constructor, so the collector runs, then go to `next`.
fn allocate_chirho(next_chirho: u32) -> CodeChirho {
    CodeChirho::LetChirho {
        closures_chirho: vec![ClosureChirho::con_chirho(
            DataConTagChirho(0),
            "I#",
            vec![ValueChirho::IntChirho(0)],
        )],
        body_chirho: next_chirho,
    }
}

/// `modifyIORef# 0 function`.
fn modify_chirho(function_address_chirho: HeapAddrChirho) -> CodeChirho {
    CodeChirho::PrimChirho {
        op_chirho: PrimOpKindChirho::ModifyIORefChirho,
        args_chirho: vec![int_chirho(0), pointer_chirho(function_address_chirho)],
    }
}

/// `catch# body handler`.
fn catch_chirho(body_chirho: HeapAddrChirho, handler_chirho: HeapAddrChirho) -> CodeChirho {
    CodeChirho::PrimChirho {
        op_chirho: PrimOpKindChirho::CatchChirho,
        args_chirho: vec![pointer_chirho(body_chirho), pointer_chirho(handler_chirho)],
    }
}

/// The `Int` an `I#` result holds, through indirections.
fn int_payload_chirho(machine_chirho: &MachineChirho, value_chirho: &ValueChirho) -> Option<i64> {
    let ValueChirho::HeapPtrChirho(address_chirho) = value_chirho else {
        return None;
    };
    let resolved_chirho = machine_chirho
        .heap_chirho
        .follow_ind_chirho(*address_chirho);
    let closure_chirho = machine_chirho.heap_chirho.read_chirho(resolved_chirho);
    match closure_chirho.payload_chirho.as_slice() {
        [ValueChirho::IntChirho(number_chirho)]
            if closure_chirho.info_chirho.name_chirho == "I#" =>
        {
            Some(*number_chirho)
        }
        _ => None,
    }
}

/// `case <thunk that allocates> of _ -> keep`, where `keep` lives only in the
/// registers the case frame saved.
#[test]
fn case_continuation_survives_collection_chirho() {
    let mut machine_chirho = stressed_chirho();
    let keep_chirho = boxed_int_chirho(&mut machine_chirho, 7);
    let scrutinee_chirho = thunk_chirho(&mut machine_chirho, 1);
    machine_chirho.code_table_chirho = vec![
        case_chirho(pointer_chirho(scrutinee_chirho), 3),
        allocate_chirho(2),
        CodeChirho::LitChirho(ValueChirho::IntChirho(1)),
        CodeChirho::ArgChirho { index_chirho: 0 },
    ];
    machine_chirho.arg_regs_chirho = vec![ValueChirho::HeapPtrChirho(keep_chirho)];

    let result_chirho = machine_chirho.run_chirho(0).unwrap();

    assert!(machine_chirho.gc_state_chirho.cycle_count_chirho() > 0);
    assert_eq!(int_payload_chirho(&machine_chirho, &result_chirho), Some(7));
}

/// `let shared = I# 42 (lazily) in case shared of _ -> <allocate> case shared
/// of _ -> shared`: `shared` lives only in a register, collections run before,
/// during and between the entries, and its body runs once.
#[test]
fn repeated_entry_evaluates_a_shared_thunk_once_chirho() {
    let mut machine_chirho = stressed_chirho();
    machine_chirho.code_table_chirho = vec![
        CodeChirho::StoreAllocThunkChirho {
            code_ptr_chirho: 4,
            name_chirho: "sharedChirho".to_string(),
            captures_chirho: vec![],
            dest_reg_chirho: 0,
            body_chirho: 1,
        },
        case_chirho(ArgSourceChirho::ArgRegChirho(0), 2),
        allocate_chirho(3),
        case_chirho(ArgSourceChirho::ArgRegChirho(0), 5),
        // 4: the shared body
        CodeChirho::ConAppChirho {
            tag_chirho: DataConTagChirho(0),
            name_chirho: "I#".to_string(),
            fields_chirho: vec![ValueChirho::IntChirho(42)],
        },
        CodeChirho::ArgChirho { index_chirho: 0 },
    ];

    let result_chirho = machine_chirho.run_chirho(0).unwrap();

    assert!(machine_chirho.gc_state_chirho.cycle_count_chirho() >= 3);
    assert_eq!(
        int_payload_chirho(&machine_chirho, &result_chirho),
        Some(42)
    );
    let ValueChirho::HeapPtrChirho(_) = result_chirho else {
        panic!("expected the shared constructor");
    };
    let built_chirho = (0..machine_chirho.heap_chirho.size_chirho())
        .map(|index_chirho| {
            machine_chirho
                .heap_chirho
                .read_chirho(HeapAddrChirho(index_chirho as u32))
        })
        .filter(|closure_chirho| closure_chirho.payload_chirho == [ValueChirho::IntChirho(42)])
        .count();
    assert_eq!(built_chirho, 1, "the shared body ran more than once");
}

/// `go n = case n of 0 -> 0; _ -> let m = n - 1 in go m`.
fn countdown_code_chirho(go_chirho: HeapAddrChirho, start_chirho: i64) -> Vec<CodeChirho> {
    vec![
        // 0: go's body
        CodeChirho::CaseLitChirho {
            scrutinee_chirho: ArgSourceChirho::ArgRegChirho(0),
            alts_chirho: vec![(ValueChirho::IntChirho(0), 1)],
            default_chirho: Some(2),
        },
        CodeChirho::LitChirho(ValueChirho::IntChirho(0)),
        CodeChirho::StoreAllocThunkChirho {
            code_ptr_chirho: 4,
            name_chirho: "predecessorChirho".to_string(),
            captures_chirho: vec![ArgSourceChirho::ArgRegChirho(0)],
            dest_reg_chirho: 1,
            body_chirho: 3,
        },
        CodeChirho::AppChirho {
            fun_chirho: go_chirho,
            args_chirho: vec![ArgSourceChirho::ArgRegChirho(1)],
        },
        // 4: m's body
        CodeChirho::PrimChirho {
            op_chirho: PrimOpKindChirho::SubIntChirho,
            args_chirho: vec![ArgSourceChirho::ArgRegChirho(0), int_chirho(1)],
        },
        // 5: the entry, go start
        CodeChirho::AppChirho {
            fun_chirho: go_chirho,
            args_chirho: vec![int_chirho(start_chirho)],
        },
    ]
}

/// A loop that builds and enters a fresh thunk on every turn: the code table
/// keeps its size, and what survives the last collection does not grow with
/// the number of turns.
#[test]
fn discarded_work_leaves_nothing_behind_chirho() {
    let mut live_chirho = Vec::new();
    for turns_chirho in [200, 400] {
        let mut machine_chirho = stressed_chirho();
        let go_chirho = function_chirho(&mut machine_chirho, 0);
        machine_chirho.code_table_chirho = countdown_code_chirho(go_chirho, turns_chirho);
        let static_size_chirho = machine_chirho.code_table_chirho.len();

        assert_eq!(
            machine_chirho.run_chirho(5).unwrap(),
            ValueChirho::IntChirho(0)
        );

        assert_eq!(machine_chirho.code_table_chirho.len(), static_size_chirho);
        let stats_chirho = machine_chirho
            .last_gc_stats_chirho
            .expect("the loop collected");
        assert!(stats_chirho.cycle_count_chirho >= turns_chirho as u64);
        live_chirho.push(stats_chirho.live_count_chirho);
    }
    assert_eq!(
        live_chirho[0], live_chirho[1],
        "the live set grew with the turns"
    );
}

/// `case (modifyIORef r f) of _ -> keep`, where `f` allocates and `keep`
/// lives only in the registers the outer case frame saved: the collection
/// inside the nested run must not take it.
#[test]
fn nested_run_keeps_the_interrupted_stack_chirho() {
    let mut machine_chirho = stressed_chirho();
    let keep_chirho = boxed_int_chirho(&mut machine_chirho, 7);
    let modify_thunk_chirho = thunk_chirho(&mut machine_chirho, 1);
    let function_address_chirho = function_chirho(&mut machine_chirho, 3);
    machine_chirho.code_table_chirho = vec![
        case_chirho(pointer_chirho(modify_thunk_chirho), 2),
        modify_chirho(function_address_chirho),
        CodeChirho::ArgChirho { index_chirho: 0 },
        // 3: the modifying function allocates, then returns 6
        allocate_chirho(4),
        CodeChirho::LitChirho(ValueChirho::IntChirho(6)),
    ];
    machine_chirho
        .iorefs_chirho
        .insert(0, ValueChirho::IntChirho(5));
    machine_chirho.arg_regs_chirho = vec![ValueChirho::HeapPtrChirho(keep_chirho)];

    let result_chirho = machine_chirho.run_chirho(0).unwrap();

    assert!(machine_chirho.gc_state_chirho.cycle_count_chirho() > 0);
    assert_eq!(int_payload_chirho(&machine_chirho, &result_chirho), Some(7));
    assert_eq!(
        machine_chirho.iorefs_chirho.get(&0),
        Some(&ValueChirho::IntChirho(6))
    );
}

/// `catch# body (\_ -> 99)`, where `body` runs `nesting boom` and
/// `boom _ = error "boom"`. Returns the run's result and the machine.
fn nested_error_run_chirho(
    nesting_chirho: fn(HeapAddrChirho) -> CodeChirho,
) -> (Result<ValueChirho, EvalErrorChirho>, MachineChirho) {
    let mut machine_chirho = stressed_chirho();
    let body_chirho = thunk_chirho(&mut machine_chirho, 1);
    let handler_chirho = function_chirho(&mut machine_chirho, 2);
    let boom_chirho = function_chirho(&mut machine_chirho, 3);
    machine_chirho.code_table_chirho = vec![
        catch_chirho(body_chirho, handler_chirho),
        nesting_chirho(boom_chirho),
        CodeChirho::LitChirho(ValueChirho::IntChirho(99)),
        CodeChirho::PrimChirho {
            op_chirho: PrimOpKindChirho::ErrorChirho,
            args_chirho: vec![ArgSourceChirho::StaticChirho(ValueChirho::StringChirho(
                "boom".to_string(),
            ))],
        },
    ];
    machine_chirho
        .iorefs_chirho
        .insert(0, ValueChirho::IntChirho(5));
    let result_chirho = machine_chirho.run_chirho(0);
    (result_chirho, machine_chirho)
}

/// `catch# (modifyIORef r boom) (\_ -> 99)`: the error raised in the nested
/// run reaches the catch frame of the run it interrupted, and `r` keeps 5.
#[test]
fn modify_error_reaches_the_enclosing_handler_chirho() {
    let (result_chirho, machine_chirho) = nested_error_run_chirho(modify_chirho);
    assert_eq!(result_chirho, Ok(ValueChirho::IntChirho(99)));
    assert_eq!(
        machine_chirho.iorefs_chirho.get(&0),
        Some(&ValueChirho::IntChirho(5))
    );
}

/// `catch# (interact boom) (\_ -> 99)`: likewise, and nothing is written.
#[test]
fn interact_error_reaches_the_enclosing_handler_chirho() {
    let (result_chirho, machine_chirho) =
        nested_error_run_chirho(|boom_chirho| CodeChirho::PrimChirho {
            op_chirho: PrimOpKindChirho::InteractChirho,
            args_chirho: vec![pointer_chirho(boom_chirho)],
        });
    assert_eq!(result_chirho, Ok(ValueChirho::IntChirho(99)));
    assert_eq!(machine_chirho.io_output_chirho, "");
}

/// `loop x = loop x`, at code 0, with a step limit of 200.
fn looping_machine_chirho() -> (MachineChirho, HeapAddrChirho) {
    let mut machine_chirho = stressed_chirho();
    machine_chirho.step_limit_chirho = 200;
    let looping_chirho = function_chirho(&mut machine_chirho, 0);
    machine_chirho.code_table_chirho = vec![CodeChirho::AppChirho {
        fun_chirho: looping_chirho,
        args_chirho: vec![ArgSourceChirho::ArgRegChirho(0)],
    }];
    (machine_chirho, looping_chirho)
}

fn is_step_limit_chirho(result_chirho: &Result<ValueChirho, EvalErrorChirho>) -> bool {
    matches!(
        result_chirho,
        Err(EvalErrorChirho::StepLimitChirho { limit_chirho: 200 })
    )
}

/// The step limit reached inside a nested run passes every handler
/// unchanged: `catch# (modifyIORef r loop) handler`, `finally# (loop 0)
/// cleanup` and `bracket# (return 1) release loop`.
#[test]
fn nested_step_limit_passes_every_handler_chirho() {
    let (mut machine_chirho, looping_chirho) = looping_machine_chirho();
    let body_chirho = thunk_chirho(&mut machine_chirho, 1);
    let handler_chirho = function_chirho(&mut machine_chirho, 2);
    machine_chirho.code_table_chirho.extend([
        modify_chirho(looping_chirho),
        CodeChirho::LitChirho(ValueChirho::IntChirho(99)),
        catch_chirho(body_chirho, handler_chirho),
    ]);
    let caught_chirho = machine_chirho.run_chirho(3);
    assert!(
        is_step_limit_chirho(&caught_chirho),
        "catch#: {caught_chirho:?}"
    );

    let (mut machine_chirho, looping_chirho) = looping_machine_chirho();
    let action_chirho = thunk_chirho(&mut machine_chirho, 1);
    let cleanup_chirho = thunk_chirho(&mut machine_chirho, 2);
    machine_chirho.code_table_chirho.extend([
        CodeChirho::AppChirho {
            fun_chirho: looping_chirho,
            args_chirho: vec![int_chirho(0)],
        },
        CodeChirho::LitChirho(ValueChirho::IntChirho(0)),
    ]);
    let finally_chirho = machine_chirho.eval_prim_chirho(
        PrimOpKindChirho::FinallyChirho,
        &[
            ValueChirho::HeapPtrChirho(action_chirho),
            ValueChirho::HeapPtrChirho(cleanup_chirho),
        ],
    );
    assert!(
        is_step_limit_chirho(&finally_chirho),
        "finally#: {finally_chirho:?}"
    );

    let (mut machine_chirho, looping_chirho) = looping_machine_chirho();
    let release_chirho = function_chirho(&mut machine_chirho, 1);
    machine_chirho
        .code_table_chirho
        .push(CodeChirho::LitChirho(ValueChirho::IntChirho(0)));
    let bracket_chirho = machine_chirho.eval_prim_chirho(
        PrimOpKindChirho::BracketChirho,
        &[
            ValueChirho::IntChirho(1),
            ValueChirho::HeapPtrChirho(release_chirho),
            ValueChirho::HeapPtrChirho(looping_chirho),
        ],
    );
    assert!(
        is_step_limit_chirho(&bracket_chirho),
        "bracket#: {bracket_chirho:?}"
    );
}

/// A closure entered once, outside any nested run, is not a root afterwards.
#[test]
fn entered_closures_are_not_pinned_chirho() {
    let mut machine_chirho = stressed_chirho();
    machine_chirho.code_table_chirho = vec![
        CodeChirho::StoreAllocThunkChirho {
            code_ptr_chirho: 3,
            name_chirho: "onceChirho".to_string(),
            captures_chirho: vec![],
            dest_reg_chirho: 0,
            body_chirho: 1,
        },
        case_chirho(ArgSourceChirho::ArgRegChirho(0), 2),
        // 2: overwrite the register, then allocate so the collector runs
        CodeChirho::StoreAllocThunkChirho {
            code_ptr_chirho: 3,
            name_chirho: "laterChirho".to_string(),
            captures_chirho: vec![],
            dest_reg_chirho: 0,
            body_chirho: 4,
        },
        CodeChirho::LitChirho(ValueChirho::IntChirho(1)),
        allocate_chirho(5),
        CodeChirho::LitChirho(ValueChirho::IntChirho(2)),
    ];

    assert_eq!(
        machine_chirho.run_chirho(0).unwrap(),
        ValueChirho::IntChirho(2)
    );

    let once_chirho = machine_chirho.heap_chirho.read_chirho(HeapAddrChirho(0));
    assert_eq!(
        once_chirho.info_chirho.tag_chirho,
        InfoTagChirho::BlackholeChirho
    );
    assert_eq!(once_chirho.info_chirho.name_chirho, "$DEAD");
}
