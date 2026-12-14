// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Closed contracts and exact owners for IO layout substitutions.
//! workflow: next-pipeline-chirho/ghc-implementation-map-chirho
use super::super::io_chirho::{HANDLE_TEXT_CHIRHO, HANDLE_TYPES_CHIRHO, STD_HANDLES_CHIRHO};
use super::*;

#[derive(Clone, Copy)]
pub(in crate::next_chirho) enum IoProviderChirho {
    HandleChirho(HandleProviderChirho),
    CompletionChirho(CompletionChirho),
}

#[derive(Clone, Copy)]
pub(in crate::next_chirho) enum HandleProviderChirho {
    StdoutChirho,
    WriteChirho,
}

#[derive(Clone, Copy)]
pub(in crate::next_chirho) enum CompletionChirho {
    ReturnChirho,
    SequenceChirho { pass_result_chirho: bool },
}

const PROVIDERS_CHIRHO: &[(&str, &str, IoProviderChirho)] = &[
    (
        STD_HANDLES_CHIRHO,
        "stdout",
        IoProviderChirho::HandleChirho(HandleProviderChirho::StdoutChirho),
    ),
    (
        HANDLE_TEXT_CHIRHO,
        "hPutStr'",
        IoProviderChirho::HandleChirho(HandleProviderChirho::WriteChirho),
    ),
    (
        BASE_MODULE_CHIRHO,
        "returnIO",
        IoProviderChirho::CompletionChirho(CompletionChirho::ReturnChirho),
    ),
    (
        BASE_MODULE_CHIRHO,
        "bindIO",
        IoProviderChirho::CompletionChirho(CompletionChirho::SequenceChirho {
            pass_result_chirho: true,
        }),
    ),
    (
        BASE_MODULE_CHIRHO,
        "thenIO",
        IoProviderChirho::CompletionChirho(CompletionChirho::SequenceChirho {
            pass_result_chirho: false,
        }),
    ),
];

pub(in crate::next_chirho) fn handle_chirho() -> OriginalNameChirho {
    original_chirho(HANDLE_TYPES_CHIRHO, "Handle", NamespaceChirho::TypeChirho)
}

impl IoProviderChirho {
    pub(in crate::next_chirho) fn contract_chirho(self) -> PrimitiveContractChirho {
        match self {
            Self::HandleChirho(handle_chirho) => handle_chirho.contract_chirho(),
            Self::CompletionChirho(completion_chirho) => completion_chirho.contract_chirho(),
        }
    }
}

impl CompletionChirho {
    pub(in crate::next_chirho) fn arity_chirho(self) -> usize {
        match self {
            Self::ReturnChirho => 1,
            Self::SequenceChirho { .. } => 2,
        }
    }

    fn contract_chirho(self) -> PrimitiveContractChirho {
        let a_chirho = InterfaceTypeChirho::BoundChirho(0);
        let io_chirho = |item_chirho| {
            InterfaceTypeChirho::AppChirho(
                Box::new(InterfaceTypeChirho::BuiltinChirho(
                    InterfaceBuiltinChirho::IOChirho,
                )),
                Box::new(item_chirho),
            )
        };
        let fun_chirho = |a_chirho, b_chirho| {
            InterfaceTypeChirho::FunChirho(Box::new(a_chirho), Box::new(b_chirho))
        };
        let (ty_chirho, count_chirho) = match self {
            Self::ReturnChirho => (fun_chirho(a_chirho.clone(), io_chirho(a_chirho)), 1),
            Self::SequenceChirho { pass_result_chirho } => {
                let result_chirho = io_chirho(InterfaceTypeChirho::BoundChirho(1));
                let continuation_chirho = if pass_result_chirho {
                    fun_chirho(a_chirho.clone(), result_chirho.clone())
                } else {
                    result_chirho.clone()
                };
                (
                    fun_chirho(
                        io_chirho(a_chirho),
                        fun_chirho(continuation_chirho, result_chirho),
                    ),
                    2,
                )
            }
        };
        PrimitiveContractChirho {
            ty_chirho,
            arity_chirho: self.arity_chirho(),
            kinds_chirho: vec![
                InterfaceTypeChirho::BuiltinChirho(
                    InterfaceBuiltinChirho::TypeChirho
                );
                count_chirho
            ],
        }
    }
}

impl HandleProviderChirho {
    fn contract_chirho(self) -> PrimitiveContractChirho {
        let handle_chirho = InterfaceTypeChirho::DeclaredChirho(handle_chirho());
        if matches!(self, HandleProviderChirho::StdoutChirho) {
            return PrimitiveContractChirho {
                kinds_chirho: Vec::new(),
                ty_chirho: handle_chirho,
                arity_chirho: 0,
            };
        }
        let string_chirho = InterfaceTypeChirho::AppChirho(
            Box::new(InterfaceTypeChirho::BuiltinChirho(
                InterfaceBuiltinChirho::ListChirho,
            )),
            Box::new(InterfaceTypeChirho::BuiltinChirho(
                InterfaceBuiltinChirho::CharChirho,
            )),
        );
        let mut result_chirho = InterfaceTypeChirho::AppChirho(
            Box::new(InterfaceTypeChirho::BuiltinChirho(
                InterfaceBuiltinChirho::IOChirho,
            )),
            Box::new(InterfaceTypeChirho::TupleChirho(Vec::new())),
        );
        for argument_chirho in [
            InterfaceTypeChirho::BuiltinChirho(InterfaceBuiltinChirho::BoolChirho),
            string_chirho,
            handle_chirho,
        ] {
            result_chirho =
                InterfaceTypeChirho::FunChirho(Box::new(argument_chirho), Box::new(result_chirho));
        }
        PrimitiveContractChirho {
            kinds_chirho: Vec::new(),
            ty_chirho: result_chirho,
            arity_chirho: 3,
        }
    }
}

pub(in crate::next_chirho) fn operation_chirho(
    name_chirho: &OriginalNameChirho,
) -> Option<IoProviderChirho> {
    if name_chirho.unit_chirho != UnitIdentityChirho::CompilerChirho
        || name_chirho.namespace_chirho != NamespaceChirho::ValueChirho
    {
        return None;
    }
    PROVIDERS_CHIRHO
        .iter()
        .find_map(|&(owner_chirho, occurrence_chirho, provider_chirho)| {
            (name_chirho.module_chirho == owner_chirho
                && name_chirho.occurrence_chirho == occurrence_chirho)
                .then_some(provider_chirho)
        })
}

pub(super) fn install_chirho(module_chirho: &str, policy_chirho: &mut LoweringPolicyChirho) {
    for &(owner_chirho, occurrence_chirho, provider_chirho) in PROVIDERS_CHIRHO {
        if module_chirho == owner_chirho {
            policy_chirho.primitive_bindings_chirho.insert(
                original_chirho(
                    owner_chirho,
                    occurrence_chirho,
                    NamespaceChirho::ValueChirho,
                ),
                provider_chirho.contract_chirho(),
            );
        }
    }
    if module_chirho == HANDLE_TYPES_CHIRHO {
        policy_chirho.opaque_data_chirho.insert(
            handle_chirho(),
            vec!["FileHandle".into(), "DuplexHandle".into()],
        );
    }
    if module_chirho == "GHC.Internal.Types" {
        policy_chirho.wired_declarations_chirho.insert(
            WiredNameChirho::IOChirho.original_chirho(),
            WiredNameChirho::IOChirho,
        );
    }
}
