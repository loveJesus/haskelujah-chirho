// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Lower the checked, specialized input into immutable Rust declarations.
//! Type subtrees and attribute records are shared even across families.

use crate::grammar_chirho::{CatalogueChirho, DeclarationChirho, ExprChirho, OptionsChirho};
use crate::{interfaces_chirho, wrappers_chirho};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

#[derive(Default)]
struct SharedChirho {
    definitions_chirho: String,
    names_chirho: BTreeMap<String, String>,
}

impl SharedChirho {
    fn intern_chirho(&mut self, kind_chirho: &str, value_chirho: String) -> String {
        if let Some(name_chirho) = self.names_chirho.get(&value_chirho) {
            return name_chirho.clone();
        }
        let name_chirho = format!("NODE_{}_CHIRHO", self.names_chirho.len());
        writeln!(
            self.definitions_chirho,
            "static {name_chirho}: {kind_chirho} = {value_chirho};"
        )
        .unwrap();
        self.names_chirho.insert(value_chirho, name_chirho.clone());
        name_chirho
    }

    fn type_ref_chirho(&mut self, ty_chirho: &ExprChirho) -> String {
        let args_chirho: Vec<_> = ty_chirho
            .args_chirho
            .iter()
            .map(|child_chirho| self.type_ref_chirho(child_chirho))
            .collect();
        let head_chirho = ty_chirho.head_chirho.as_str();
        let node_chirho = match (head_chirho, args_chirho.as_slice()) {
            ("=>", [context_chirho, rest_chirho]) => {
                format!("QualifiedChirho({context_chirho},{rest_chirho})")
            }
            ("->" | "%n1" | "%n2", [domain_chirho, range_chirho]) => {
                let multiplicity_chirho = head_chirho.strip_prefix('%');
                format!(
                    "FunctionChirho {{ multiplicity_chirho: {multiplicity_chirho:?}, domain_chirho: {domain_chirho}, range_chirho: {range_chirho} }}"
                )
            }
            ("(# #)", _) => format!("UnboxedTupleChirho(&[{}])", args_chirho.join(",")),
            ("VECTOR" | "VECTUPLE" | "INTVECTUPLE" | "SCALAR", _) => {
                panic!("unexpanded {head_chirho}")
            }
            (_, []) if ty_chirho.variable_chirho() => format!("VariableChirho({head_chirho:?})"),
            _ => {
                assert!(!ty_chirho.variable_chirho());
                format!(
                    "ApplicationChirho({head_chirho:?}, &[{}])",
                    args_chirho.join(",")
                )
            }
        };
        let name_chirho = self.intern_chirho("TypeChirho", format!("TypeChirho::{node_chirho}"));
        format!("&{name_chirho}")
    }

    fn signature_chirho(&mut self, entry_chirho: &DeclarationChirho) -> String {
        let binders_chirho = interfaces_chirho::quantified_chirho(entry_chirho);
        let ty_chirho = self.type_ref_chirho(&entry_chirho.ty_chirho);
        let fixity_chirho = fixity_chirho(&entry_chirho.options_chirho["fixity"]);
        format!(
            "SignatureChirho {{ name_chirho: {:?}, binders_chirho: &[{binders_chirho}], ty_chirho: {ty_chirho}, fixity_chirho: {fixity_chirho} }}",
            entry_chirho.name_chirho
        )
    }

    fn operation_chirho(&mut self, tag_chirho: usize, entry_chirho: &DeclarationChirho) -> String {
        let sig_chirho = self.signature_chirho(entry_chirho);
        let attr_chirho = self.intern_chirho(
            "AttributesChirho",
            attributes_chirho(&entry_chirho.options_chirho),
        );
        let vector_chirho = entry_chirho.vector_chirho.as_ref().map_or_else(
            || "None".into(),
            |spec_chirho| format!("Some({})", spec_chirho.rust_chirho()),
        );
        format!(
            "PrimOpChirho {{ tag_chirho: {tag_chirho}, constructor_chirho: {:?}, comparison_chirho: {}, signature_chirho: {sig_chirho}, attributes_chirho: &{attr_chirho}, vector_chirho: {vector_chirho}, has_wrapper_chirho: {} }}",
            entry_chirho.constructor_chirho,
            entry_chirho.comparison_chirho,
            wrappers_chirho::wanted_chirho(entry_chirho)
        )
    }
}

fn fixity_chirho(text_chirho: &str) -> String {
    if text_chirho == "Nothing" {
        return "None".into();
    }
    let (token_chirho, digits_chirho) = text_chirho.split_once(' ').expect("fixity precedence");
    let direction_chirho = match token_chirho {
        "infix" => "NonAssociative",
        "infixl" => "Left",
        "infixr" => "Right",
        _ => panic!("unrecognized fixity {text_chirho}"),
    };
    let precedence_chirho: u8 = digits_chirho.parse().expect("numeric fixity");
    assert!(precedence_chirho <= 9);
    format!(
        "Some(FixityChirho {{ direction_chirho: DirectionChirho::{direction_chirho}Chirho, precedence_chirho: {precedence_chirho} }})"
    )
}

fn attributes_chirho(opts_chirho: &OptionsChirho) -> String {
    let boolean_chirho = |field_chirho: &str| match opts_chirho[field_chirho].as_str() {
        "True" => true,
        "False" => false,
        _ => panic!("expected boolean option for {field_chirho}"),
    };
    let effect_chirho = opts_chirho["effect"].as_str();
    assert!(matches!(
        effect_chirho,
        "NoEffect" | "CanFail" | "ReadWriteEffect" | "ThrowsException"
    ));
    let warning_chirho = opts_chirho["can_fail_warning"].as_str();
    assert!(matches!(
        warning_chirho,
        "YesWarnCanFail" | "WarnIfEffectIsCanFail" | "DoNotWarnCanFail"
    ));
    let bits_chirho = match opts_chirho["defined_bits"].as_str() {
        "Nothing" => None,
        digits_chirho => Some(digits_chirho.parse::<u16>().expect("integer bit count")),
    };
    format!(
        "AttributesChirho {{ effect_chirho: EffectChirho::{effect_chirho}Chirho, can_fail_warning_chirho: {warning_chirho:?}, out_of_line_chirho: {}, commutable_chirho: {}, code_size_chirho: {:?}, work_free_chirho: {:?}, cheap_chirho: {:?}, strictness_chirho: {:?}, deprecated_message_chirho: {:?}, div_like_chirho: {}, defined_bits_chirho: {bits_chirho:?} }}",
        boolean_chirho("out_of_line"),
        boolean_chirho("commutable"),
        opts_chirho["code_size"],
        opts_chirho["work_free"],
        opts_chirho["cheap"],
        opts_chirho["strictness"],
        opts_chirho["deprecated_msg"],
        boolean_chirho("div_like")
    )
}

pub fn emit_chirho(catalogue_chirho: &CatalogueChirho) -> String {
    let mut types_chirho = catalogue_chirho.types_chirho.clone();
    let mut pseudo_chirho = catalogue_chirho.pseudo_chirho.clone();
    for entry_chirho in interfaces_chirho::additional_chirho() {
        if matches!(entry_chirho.name_chirho.as_str(), "TYPE" | "CONSTRAINT") {
            types_chirho.push(entry_chirho);
        } else {
            pseudo_chirho.push(entry_chirho);
        }
    }
    for table_chirho in [&mut types_chirho, &mut pseudo_chirho] {
        table_chirho.sort_by(|a_chirho, b_chirho| a_chirho.name_chirho.cmp(&b_chirho.name_chirho));
        assert!(
            table_chirho
                .windows(2)
                .all(|pair_chirho| pair_chirho[0].name_chirho != pair_chirho[1].name_chirho),
            "duplicate primitive name"
        );
    }
    let mut shared_chirho = SharedChirho::default();
    let mut out_chirho = interfaces_chirho::types_chirho(&types_chirho);
    out_chirho.push_str("pub static WIRED_VALUES_CHIRHO: &[SignatureChirho] = &[\n");
    let mut names_chirho = BTreeSet::new();
    for entry_chirho in &pseudo_chirho {
        assert!(names_chirho.insert(&entry_chirho.name_chirho));
        writeln!(
            out_chirho,
            "{},",
            shared_chirho.signature_chirho(entry_chirho)
        )
        .unwrap();
    }
    out_chirho.push_str("];\npub static OPERATIONS_CHIRHO: &[PrimOpChirho] = &[\n");
    let mut index_chirho = BTreeMap::new();
    let mut constructors_chirho = BTreeSet::new();
    for (tag_chirho, entry_chirho) in catalogue_chirho.operations_chirho.iter().enumerate() {
        assert!(
            names_chirho.insert(&entry_chirho.name_chirho),
            "duplicate occurrence {}",
            entry_chirho.name_chirho
        );
        assert!(
            constructors_chirho.insert(&entry_chirho.constructor_chirho),
            "duplicate constructor {}",
            entry_chirho.constructor_chirho
        );
        index_chirho.insert(&entry_chirho.name_chirho, tag_chirho);
        writeln!(
            out_chirho,
            "{},",
            shared_chirho.operation_chirho(tag_chirho, entry_chirho)
        )
        .unwrap();
    }
    let by_name_chirho: Vec<_> = index_chirho.into_values().collect();
    writeln!(
        out_chirho,
        "];\nstatic OP_INDEX_CHIRHO: &[usize] = &{by_name_chirho:?};"
    )
    .unwrap();
    out_chirho.push_str(&shared_chirho.definitions_chirho);
    out_chirho
}
