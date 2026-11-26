// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Keep the Next-to-native refusal checks with the native backends.
//! workflow: next-pipeline-chirho/crate-extraction-chirho

use haskelujah_core_chirho::CoreModuleChirho;
use haskelujah_next_chirho::compile_source_chirho;

#[test]
fn native_consumers_refuse_opaque_integers_before_emission_chirho() {
    let core_chirho = compile_source_chirho(
        "{-# LANGUAGE RebindableSyntax #-}\n\
         module ExactHugeChirho where\n\
         fromInteger valueChirho = valueChirho\n\
         resultChirho = 340282366920938463463374607431768211457\n",
    )
    .unwrap();
    assert_native_refusal_chirho(&core_chirho);
}

#[test]
fn arithmetic_without_a_literal_is_refused_by_every_unimplemented_native_bridge_chirho() {
    let source_chirho = "{-# LANGUAGE NoImplicitPrelude #-}\nmodule PrimitiveOnlyChirho where\nimport GHC.Internal.Bignum.Integer (Integer, integerAdd)\nplusChirho :: Integer -> Integer -> Integer\nplusChirho = integerAdd\n";
    let core_chirho = compile_source_chirho(source_chirho).unwrap();
    assert!(
        !core_chirho.uses_primitive_chirho(
            haskelujah_core_chirho::expr_chirho::INTEGER_LITERAL_PRIMOP_CHIRHO
        )
    );
    assert!(core_chirho.requires_opaque_integer_runtime_chirho());
    assert_native_refusal_chirho(&core_chirho);
}

#[test]
fn int_only_core_refuses_every_unsupported_native_bridge_chirho() {
    native_refusal_chirho("%next:int-add-chirho");
}

#[test]
fn show_only_core_refuses_every_unsupported_native_bridge_chirho() {
    for name_chirho in ["%next:show-int-chirho", "%next:show-integer-chirho"] {
        native_refusal_chirho(name_chirho);
    }
}

fn native_refusal_chirho(name_chirho: &str) {
    use haskelujah_core_chirho::expr_chirho::{CoreExprChirho, CoreLitChirho};
    native_expression_refusal_chirho(CoreExprChirho::PrimOpChirho {
        name_chirho: name_chirho.into(),
        args_chirho: vec![
            CoreExprChirho::LitChirho(CoreLitChirho::IntChirho(1)),
            CoreExprChirho::LitChirho(CoreLitChirho::IntChirho(2)),
        ],
    });
}

#[test]
fn stdout_without_a_primop_refuses_every_unsupported_native_bridge_chirho() {
    native_expression_refusal_chirho(haskelujah_core_chirho::CoreExprChirho::ConAppChirho {
        con_name_chirho: haskelujah_runtime_chirho::io_chirho::STDOUT_KEY_CHIRHO.into(),
        args_chirho: Vec::new(),
    });
}

#[test]
fn io_leaves_refuse_every_unsupported_native_bridge_chirho() {
    for operation_chirho in [
        haskelujah_runtime_chirho::io_chirho::IoOperationChirho::PREPARE_CHIRHO,
        haskelujah_runtime_chirho::io_chirho::IoOperationChirho::APPEND_CHIRHO,
        haskelujah_runtime_chirho::io_chirho::IoOperationChirho::FinishChirho,
    ] {
        native_refusal_chirho(operation_chirho.primitive_chirho());
    }
}

fn native_expression_refusal_chirho(expression_chirho: haskelujah_core_chirho::CoreExprChirho) {
    let mut core_chirho = compile_source_chirho(
        "module IntOnlyChirho where\nresultChirho :: Int\nresultChirho = 3\n",
    )
    .unwrap();
    let mut binding_chirho = core_chirho
        .bindings_chirho
        .iter()
        .find(|binding_chirho| {
            core_chirho
                .names_chirho
                .get(&binding_chirho.binder_chirho.id_chirho)
                .is_some_and(|name_chirho| name_chirho == "resultChirho")
        })
        .unwrap()
        .clone();
    binding_chirho.rhs_chirho = expression_chirho;
    core_chirho.bindings_chirho = vec![binding_chirho];
    assert!(
        !core_chirho.uses_primitive_chirho(
            haskelujah_core_chirho::expr_chirho::INTEGER_LITERAL_PRIMOP_CHIRHO
        )
    );
    assert!(core_chirho.requires_opaque_integer_runtime_chirho());
    assert_native_refusal_chirho(&core_chirho);
}

fn assert_native_refusal_chirho(core_chirho: &CoreModuleChirho) {
    for result_chirho in [
        haskelujah_backend_llvm_chirho::try_compile_core_to_llvm_chirho(core_chirho).map(|_| ()),
        haskelujah_backend_llvm_chirho::try_compile_core_to_llvm_executable_chirho(core_chirho)
            .map(|_| ()),
        haskelujah_backend_wasm_chirho::try_compile_core_to_wasm_chirho(core_chirho).map(|_| ()),
        haskelujah_backend_wasm_chirho::try_compile_core_to_wasm_executable_chirho(core_chirho)
            .map(|_| ()),
        haskelujah_backend_cranelift_chirho::compile_core_to_object_chirho(
            core_chirho,
            &Default::default(),
        )
        .map(|_| ()),
        haskelujah_backend_cranelift_chirho::compile_core_to_object_executable_chirho(
            core_chirho,
            &Default::default(),
        )
        .map(|_| ()),
        haskelujah_backend_cranelift_chirho::jit_chirho::jit_execute_chirho(core_chirho)
            .map(|_| ()),
    ] {
        assert!(result_chirho.unwrap_err().contains("Integer"));
    }
}
