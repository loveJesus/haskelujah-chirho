// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Compare with PrimReferenceChirho.hs through ordinary public data.
//! Variables are positions, never spellings. Type applications here, as
//! in GHC's projection, list only the source-visible arguments.

use crate::*;
use std::fmt::Write;

const LIFTED_CHIRHO: &str = "TYPE(BoxedRep(Lifted()))";

fn reference_chirho(scope_chirho: &[&str], name_chirho: &str) -> String {
    let index_chirho = scope_chirho
        .iter()
        .position(|&item_chirho| item_chirho == name_chirho)
        .unwrap_or_else(|| panic!("unknown binder {name_chirho}"));
    format!("v{index_chirho}")
}

fn parameter_chirho(
    scope_chirho: &mut Vec<&str>,
    binder_chirho: BinderChirho,
    role_chirho: Option<RoleChirho>,
) -> String {
    let visibility_chirho = match binder_chirho.visibility_chirho {
        VisibilityChirho::InferredChirho => 'I',
        VisibilityChirho::SpecifiedChirho => 'S',
        VisibilityChirho::RequiredChirho => 'R',
    };
    let role_chirho = match role_chirho {
        Some(RoleChirho::NominalChirho) => "N",
        Some(RoleChirho::RepresentationalChirho) => "R",
        Some(RoleChirho::PhantomChirho) => "P",
        None => "",
    };
    let kind_chirho = match binder_chirho.kind_chirho {
        KindChirho::TypeChirho => LIFTED_CHIRHO.into(),
        KindChirho::RuntimeRepChirho => "RuntimeRep()".into(),
        KindChirho::LevityChirho => "Levity()".into(),
        KindChirho::MultiplicityChirho => "Multiplicity()".into(),
        KindChirho::VariableChirho(variable_chirho) => {
            reference_chirho(scope_chirho, variable_chirho)
        }
        KindChirho::TypeAtChirho(rep_chirho) => {
            format!("TYPE({})", reference_chirho(scope_chirho, rep_chirho))
        }
        KindChirho::BoxedAtChirho(levity_chirho) => format!(
            "TYPE(BoxedRep({}))",
            reference_chirho(scope_chirho, levity_chirho)
        ),
    };
    assert!(!scope_chirho.contains(&binder_chirho.name_chirho));
    scope_chirho.push(binder_chirho.name_chirho);
    format!("{visibility_chirho}{role_chirho}:{kind_chirho};")
}

fn result_kind_chirho(rep_chirho: RepresentationChirho) -> String {
    use RepresentationChirho::*;
    let name_chirho = match rep_chirho {
        LiftedChirho => return LIFTED_CHIRHO.into(),
        UnliftedBoxChirho => "BoxedRep(Unlifted())",
        ZeroBitsChirho => "TupleRep([]())",
        AddressChirho => "AddrRep()",
        IntChirho => "IntRep()",
        Int8Chirho => "Int8Rep()",
        Int16Chirho => "Int16Rep()",
        Int32Chirho => "Int32Rep()",
        Int64Chirho => "Int64Rep()",
        WordChirho => "WordRep()",
        Word8Chirho => "Word8Rep()",
        Word16Chirho => "Word16Rep()",
        Word32Chirho => "Word32Rep()",
        Word64Chirho => "Word64Rep()",
        FloatChirho => "FloatRep()",
        DoubleChirho => "DoubleRep()",
        VectorChirho(vector_chirho) => {
            return format!(
                "TYPE(VecRep(Vec{}(),{}ElemRep()))",
                vector_chirho.lanes_chirho, vector_chirho.element_chirho
            );
        }
    };
    format!("TYPE({name_chirho})")
}

fn application_chirho(
    scope_chirho: &[&str],
    name_chirho: &str,
    args_chirho: &[&TypeChirho],
) -> String {
    let parts_chirho = args_chirho
        .iter()
        .map(|arg_chirho| render_chirho(scope_chirho, arg_chirho))
        .collect::<Vec<_>>();
    format!("{name_chirho}({})", parts_chirho.join(","))
}

fn render_chirho(scope_chirho: &[&str], ty_chirho: &TypeChirho) -> String {
    match ty_chirho {
        TypeChirho::VariableChirho(var_chirho) => reference_chirho(scope_chirho, var_chirho),
        TypeChirho::ApplicationChirho(name_chirho, args_chirho) => {
            application_chirho(scope_chirho, name_chirho, args_chirho)
        }
        TypeChirho::UnboxedTupleChirho(elements_chirho) => {
            application_chirho(scope_chirho, "tuple", elements_chirho)
        }
        TypeChirho::FunctionChirho {
            multiplicity_chirho,
            domain_chirho,
            range_chirho,
        } => {
            let arrow_chirho = multiplicity_chirho.map_or_else(
                || "->".into(),
                |name_chirho| format!("%{}", reference_chirho(scope_chirho, name_chirho)),
            );
            application_chirho(scope_chirho, &arrow_chirho, &[domain_chirho, range_chirho])
        }
        TypeChirho::QualifiedChirho(predicate_chirho, body_chirho) => {
            application_chirho(scope_chirho, "=>", &[predicate_chirho, body_chirho])
        }
    }
}

fn signature_chirho(sig_chirho: &SignatureChirho) -> String {
    let mut scope_chirho = Vec::new();
    let mut text_chirho = String::new();
    for &binder_chirho in sig_chirho.binders_chirho {
        text_chirho.push_str(&parameter_chirho(&mut scope_chirho, binder_chirho, None));
    }
    text_chirho.push_str(&render_chirho(&scope_chirho, sig_chirho.ty_chirho));
    text_chirho
}

fn fixity_chirho(fixity_chirho: Option<FixityChirho>) -> String {
    let Some(value_chirho) = fixity_chirho else {
        return "-".into();
    };
    let direction_chirho = match value_chirho.direction_chirho {
        DirectionChirho::LeftChirho => "L",
        DirectionChirho::RightChirho => "R",
        DirectionChirho::NonAssociativeChirho => "N",
    };
    format!("{}{direction_chirho}", value_chirho.precedence_chirho)
}

fn boolean_chirho(value_chirho: bool) -> &'static str {
    if value_chirho { "True" } else { "False" }
}

pub fn api_chirho() -> String {
    let mut output_chirho = String::new();
    for op_chirho in OPERATIONS_CHIRHO {
        let sig_chirho = &op_chirho.signature_chirho;
        let cat_chirho = if op_chirho.comparison_chirho {
            "compare"
        } else {
            "general"
        };
        let effect_chirho = match op_chirho.attributes_chirho.effect_chirho {
            EffectChirho::NoEffectChirho => "NoEffect",
            EffectChirho::CanFailChirho => "CanFail",
            EffectChirho::ThrowsExceptionChirho => "ThrowsException",
            EffectChirho::ReadWriteEffectChirho => "ReadWriteEffect",
        };
        writeln!(
            output_chirho,
            "op\t{}\t{}\t{cat_chirho}\t{effect_chirho}\t{}\t{}\t{}",
            op_chirho.tag_chirho,
            sig_chirho.name_chirho,
            boolean_chirho(op_chirho.attributes_chirho.out_of_line_chirho),
            fixity_chirho(sig_chirho.fixity_chirho),
            signature_chirho(sig_chirho)
        )
        .unwrap();
    }
    for tc_chirho in PRIMITIVE_TYPES_CHIRHO {
        let mut scope_chirho = Vec::new();
        write!(output_chirho, "type\t{}\t", tc_chirho.name_chirho).unwrap();
        for &(binder_chirho, role_chirho) in tc_chirho.parameters_chirho {
            output_chirho.push_str(&parameter_chirho(
                &mut scope_chirho,
                binder_chirho,
                Some(role_chirho),
            ));
        }
        writeln!(
            output_chirho,
            "{}",
            result_kind_chirho(tc_chirho.representation_chirho)
        )
        .unwrap();
    }
    for sig_chirho in WIRED_VALUES_CHIRHO {
        writeln!(
            output_chirho,
            "wired\t{}\t{}\t{}",
            sig_chirho.name_chirho,
            fixity_chirho(sig_chirho.fixity_chirho),
            signature_chirho(sig_chirho)
        )
        .unwrap();
    }
    output_chirho
}

pub fn attributes_chirho() -> String {
    let mut output_chirho = String::new();
    for op_chirho in OPERATIONS_CHIRHO {
        let attr_chirho = op_chirho.attributes_chirho;
        let bits_chirho = attr_chirho
            .defined_bits_chirho
            .map_or_else(|| "-".into(), |n_chirho| n_chirho.to_string());
        let cells_chirho = [
            op_chirho.constructor_chirho,
            op_chirho.signature_chirho.name_chirho,
            attr_chirho.can_fail_warning_chirho,
            boolean_chirho(attr_chirho.commutable_chirho),
            attr_chirho.code_size_chirho,
            attr_chirho.work_free_chirho,
            attr_chirho.cheap_chirho,
            attr_chirho.strictness_chirho,
            attr_chirho.deprecated_message_chirho,
            boolean_chirho(attr_chirho.div_like_chirho),
            &bits_chirho,
        ];
        let row_chirho: Vec<_> = cells_chirho
            .iter()
            .map(|cell_chirho| {
                cell_chirho
                    .replace('\\', "\\\\")
                    .replace('\t', "\\t")
                    .replace('\n', "\\n")
            })
            .collect();
        writeln!(output_chirho, "{}", row_chirho.join("\t")).unwrap();
    }
    output_chirho
}
