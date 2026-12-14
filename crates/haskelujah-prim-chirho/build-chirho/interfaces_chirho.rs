// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Wired facts absent from primops.txt.pp come from GHC.Builtin.Types.Prim
//! and GHC.Types.Id.Make of the same release. Check the visible parameters
//! before attaching this information. An unfamiliar type has no fallback.

use crate::grammar_chirho::{DeclarationChirho, ExprChirho};
use std::fmt::Write;

const TYPE_CHIRHO: &str = "TypeChirho";
const REP_CHIRHO: &str = "RuntimeRepChirho";
const MULT_CHIRHO: &str = "MultiplicityChirho";
const BOX_CHIRHO: &str = "BoxedAtChirho(\"l1\")";
const OPEN_A_CHIRHO: &str = "TypeAtChirho(\"r1\")";
const OPEN_B_CHIRHO: &str = "TypeAtChirho(\"r2\")";

fn binder_chirho(name_chirho: &str, kind_chirho: &str, visibility_chirho: &str) -> String {
    format!(
        "BinderChirho {{ name_chirho: {name_chirho:?}, kind_chirho: KindChirho::{kind_chirho}, visibility_chirho: VisibilityChirho::{visibility_chirho}Chirho }}"
    )
}

fn parameters_chirho(ty_chirho: &ExprChirho) -> String {
    let mut roles_chirho = Vec::new();
    let mut supplied_chirho = ty_chirho.args_chirho.iter();
    let mut parameter_chirho =
        |name_chirho: &str, kind_chirho: &str, visibility_chirho: &str, role_chirho: &str| {
            if visibility_chirho == "Required" {
                let formal_chirho = supplied_chirho.next().expect("missing visible parameter");
                assert_eq!(formal_chirho.head_chirho, name_chirho);
                assert!(formal_chirho.args_chirho.is_empty());
            }
            let binder_chirho = binder_chirho(name_chirho, kind_chirho, visibility_chirho);
            roles_chirho.push(format!(
                "({binder_chirho}, RoleChirho::{role_chirho}Chirho)"
            ));
        };
    let nominal_chirho = "Nominal";
    let repr_chirho = "Representational";
    let name_chirho = ty_chirho.head_chirho.as_str();
    match name_chirho {
        "TYPE" | "CONSTRAINT" => parameter_chirho("r", REP_CHIRHO, "Required", nominal_chirho),
        "FUN" => {
            parameter_chirho("m", MULT_CHIRHO, "Required", nominal_chirho);
            parameter_chirho("r1", REP_CHIRHO, "Inferred", nominal_chirho);
            parameter_chirho("r2", REP_CHIRHO, "Inferred", nominal_chirho);
            parameter_chirho("a", OPEN_A_CHIRHO, "Required", repr_chirho);
            parameter_chirho("b", OPEN_B_CHIRHO, "Required", repr_chirho);
        }
        "Proxy#" => {
            parameter_chirho("k", TYPE_CHIRHO, "Specified", nominal_chirho);
            parameter_chirho("a", "VariableChirho(\"k\")", "Required", "Phantom");
        }
        "State#" | "MutableByteArray#" => {
            parameter_chirho("s", TYPE_CHIRHO, "Required", nominal_chirho)
        }
        "PromptTag#" => parameter_chirho("a", TYPE_CHIRHO, "Required", repr_chirho),
        "Array#" | "SmallArray#" | "Weak#" | "StablePtr#" | "StableName#" | "MutableArray#"
        | "SmallMutableArray#" | "MVar#" | "TVar#" | "MutVar#" => {
            parameter_chirho("l1", "LevityChirho", "Inferred", nominal_chirho);
            if matches!(
                name_chirho,
                "MutableArray#" | "SmallMutableArray#" | "MVar#" | "TVar#" | "MutVar#"
            ) {
                parameter_chirho("s", TYPE_CHIRHO, "Required", nominal_chirho);
            }
            let variable_chirho = if name_chirho == "Weak#" { "b" } else { "a" };
            let role_chirho = if name_chirho == "StableName#" {
                "Phantom"
            } else {
                repr_chirho
            };
            parameter_chirho(variable_chirho, BOX_CHIRHO, "Required", role_chirho);
        }
        _ => (),
    }
    assert!(
        supplied_chirho.next().is_none(),
        "unknown type parameter for {name_chirho}"
    );
    roles_chirho.join(",")
}

fn representation_chirho(entry_chirho: &DeclarationChirho) -> String {
    if let Some(vector_chirho) = &entry_chirho.vector_chirho {
        return format!("VectorChirho({})", vector_chirho.rust_chirho());
    }
    let kind_chirho = match entry_chirho.name_chirho.as_str() {
        "RealWorld" | "BCO" | "FUN" | "TYPE" | "CONSTRAINT" => "Lifted",
        "Addr#" | "StablePtr#" => "Address",
        "State#" | "Proxy#" => "ZeroBits",
        "Char#" => "Word",
        scalar_chirho @ ("Word#" | "Word8#" | "Word16#" | "Word32#" | "Word64#" | "Int#"
        | "Int8#" | "Int16#" | "Int32#" | "Int64#" | "Float#" | "Double#") => {
            scalar_chirho.strip_suffix('#').unwrap()
        }
        "Array#" | "ByteArray#" | "SmallArray#" | "Weak#" | "StableName#" | "MutableArray#"
        | "MutableByteArray#" | "SmallMutableArray#" | "MVar#" | "TVar#" | "MutVar#"
        | "Compact#" | "ThreadId#" | "StackSnapshot#" | "PromptTag#" => "UnliftedBox",
        unknown_chirho => panic!("no GHC representation for {unknown_chirho}"),
    };
    format!("{kind_chirho}Chirho")
}

pub fn types_chirho(entries_chirho: &[DeclarationChirho]) -> String {
    let mut output_chirho =
        String::from("pub static PRIMITIVE_TYPES_CHIRHO: &[PrimitiveTypeChirho] = &[\n");
    // A representation and a type have different equality. Generate one
    // compact identity for all heads with the same machine representation.
    let mut representatives_chirho = std::collections::BTreeMap::new();
    let mut keys_chirho = Vec::with_capacity(entries_chirho.len());
    for (index_chirho, entry_chirho) in entries_chirho.iter().enumerate() {
        assert_eq!(entry_chirho.name_chirho, entry_chirho.ty_chirho.head_chirho);
        let parameters_chirho = parameters_chirho(&entry_chirho.ty_chirho);
        let rep_chirho = representation_chirho(entry_chirho);
        let key_chirho = *representatives_chirho
            .entry(rep_chirho.clone())
            .or_insert_with(|| u16::try_from(index_chirho).expect("primitive table exceeds u16"));
        keys_chirho.push(key_chirho);
        writeln!(output_chirho, "PrimitiveTypeChirho {{ name_chirho: {:?}, parameters_chirho: &[{parameters_chirho}], representation_chirho: RepresentationChirho::{rep_chirho} }},", entry_chirho.name_chirho).unwrap();
    }
    output_chirho.push_str("];\n");
    writeln!(
        output_chirho,
        "static REPRESENTATIVES_CHIRHO: &[u16] = &{keys_chirho:?};"
    )
    .unwrap();
    output_chirho
}

fn variables_chirho<'src_chirho>(
    ty_chirho: &'src_chirho ExprChirho,
    ordered_chirho: &mut Vec<&'src_chirho str>,
) {
    if ty_chirho.variable_chirho() && !ordered_chirho.contains(&ty_chirho.head_chirho.as_str()) {
        ordered_chirho.push(&ty_chirho.head_chirho);
    }
    for child_chirho in &ty_chirho.args_chirho {
        variables_chirho(child_chirho, ordered_chirho);
    }
}

/// Inferred variables precede the explicitly applicable binders, each
/// group in order of first occurrence. Coerce shares one representation.
pub fn quantified_chirho(entry_chirho: &DeclarationChirho) -> String {
    let mut ordered_chirho = Vec::new();
    variables_chirho(&entry_chirho.ty_chirho, &mut ordered_chirho);
    let mut inferred_chirho = Vec::new();
    let mut specified_chirho = Vec::new();
    let mut infer_chirho = |name_chirho: &str, kind_chirho: &str| {
        let binder_chirho = binder_chirho(name_chirho, kind_chirho, "Inferred");
        if !inferred_chirho.contains(&binder_chirho) {
            inferred_chirho.push(binder_chirho);
        }
    };
    let name_chirho = entry_chirho.name_chirho.as_str();
    for variable_chirho in ordered_chirho {
        let kind_chirho = match (name_chirho, variable_chirho) {
            ("proxy#", "a") => {
                infer_chirho("k", TYPE_CHIRHO);
                "VariableChirho(\"k\")"
            }
            ("coerce", "a" | "b") => {
                infer_chirho("r1", REP_CHIRHO);
                OPEN_A_CHIRHO
            }
            (_, "a" | "b" | "c" | "s") => TYPE_CHIRHO,
            (_, "a_reppoly") => {
                infer_chirho("r1", REP_CHIRHO);
                OPEN_A_CHIRHO
            }
            (_, "b_reppoly") => {
                infer_chirho("r2", REP_CHIRHO);
                OPEN_B_CHIRHO
            }
            ("rightSection", "c_reppoly") => {
                infer_chirho("r3", REP_CHIRHO);
                "TypeAtChirho(\"r3\")"
            }
            (_, "a_levpoly") => {
                infer_chirho("l1", "LevityChirho");
                BOX_CHIRHO
            }
            (_, "b_levpoly") => {
                infer_chirho("l2", "LevityChirho");
                "BoxedAtChirho(\"l2\")"
            }
            _ => panic!("unknown variable {variable_chirho} in {name_chirho}"),
        };
        specified_chirho.push(binder_chirho(variable_chirho, kind_chirho, "Specified"));
    }
    if matches!(name_chirho, "leftSection" | "rightSection") {
        infer_chirho("n1", MULT_CHIRHO);
        if name_chirho == "rightSection" {
            infer_chirho("n2", MULT_CHIRHO);
        }
    }
    inferred_chirho.extend(specified_chirho);
    inferred_chirho.join(",")
}

/// Additional exports in exposedPrimTyCons and ghcPrimIds that are not
/// emitted by the primop generator. Keep these separate from actual primops.
pub fn additional_chirho() -> impl Iterator<Item = DeclarationChirho> {
    let expr_chirho = ExprChirho::new_chirho;
    let var_chirho = ExprChirho::atom_chirho;
    let a_chirho = var_chirho("a_reppoly");
    let b_chirho = var_chirho("b_reppoly");
    let c_chirho = var_chirho("c_reppoly");
    let left_chirho = expr_chirho("%n1", vec![a_chirho.clone(), b_chirho.clone()]);
    let function_chirho = expr_chirho(
        "%n1",
        vec![
            a_chirho.clone(),
            expr_chirho("%n2", vec![b_chirho.clone(), c_chirho.clone()]),
        ],
    );
    let swapped_chirho = expr_chirho(
        "%n2",
        vec![b_chirho, expr_chirho("%n1", vec![a_chirho, c_chirho])],
    );
    [
        ("TYPE", expr_chirho("TYPE", vec![var_chirho("r")])),
        (
            "CONSTRAINT",
            expr_chirho("CONSTRAINT", vec![var_chirho("r")]),
        ),
        (
            "leftSection",
            expr_chirho("->", vec![left_chirho.clone(), left_chirho]),
        ),
        (
            "rightSection",
            expr_chirho("->", vec![function_chirho, swapped_chirho]),
        ),
    ]
    .into_iter()
    .map(|(name_chirho, ty_chirho)| DeclarationChirho {
        name_chirho: name_chirho.into(),
        constructor_chirho: String::new(),
        comparison_chirho: false,
        ty_chirho,
        options_chirho: [("fixity".into(), "Nothing".into())].into(),
        vector_chirho: None,
    })
}
