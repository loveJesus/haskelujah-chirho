// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Reproduce genprimopcode --make-haskell-wrappers. The generator's other
//! Haskell output is Haddock input and must never supply executable bodies.

use crate::grammar_chirho::{DeclarationChirho, ExprChirho};
use std::collections::BTreeSet;
use std::fmt::Write;

pub fn wanted_chirho(operation_chirho: &DeclarationChirho) -> bool {
    operation_chirho.vector_chirho.is_none() && operation_chirho.name_chirho != "tagToEnum#"
}

fn qualified_chirho(module_chirho: &str, name_chirho: &str) -> String {
    if name_chirho.starts_with(|c_chirho: char| c_chirho.is_ascii_alphabetic()) {
        format!("{module_chirho}{name_chirho}")
    } else {
        format!("({module_chirho}{name_chirho})")
    }
}

fn constructors_chirho<'src_chirho>(
    ty_chirho: &'src_chirho ExprChirho,
    seen_chirho: &mut BTreeSet<&'src_chirho str>,
    names_chirho: &mut Vec<&'src_chirho str>,
) {
    for child_chirho in &ty_chirho.args_chirho {
        constructors_chirho(child_chirho, seen_chirho, names_chirho);
    }
    let name_chirho = ty_chirho.head_chirho.as_str();
    if !ty_chirho.variable_chirho()
        && !matches!(name_chirho, "->" | "=>" | "(# #)" | "()" | "Bool")
        && seen_chirho.insert(name_chirho)
    {
        names_chirho.push(name_chirho);
    }
}

fn arrow_chirho(ty_chirho: &ExprChirho) -> bool {
    matches!(ty_chirho.head_chirho.as_str(), "->" | "=>") && ty_chirho.args_chirho.len() == 2
}

/// GHC prints application arguments in atomic position, including nullary
/// constructors, and the left side of an arrow in application position.
fn pretty_chirho(ty_chirho: &ExprChirho) -> String {
    let name_chirho = ty_chirho.head_chirho.as_str();
    let args_chirho = &ty_chirho.args_chirho;
    if arrow_chirho(ty_chirho) {
        let mut left_chirho = pretty_chirho(&args_chirho[0]);
        if arrow_chirho(&args_chirho[0]) {
            left_chirho = format!("({left_chirho})");
        }
        return format!(
            "{left_chirho} {name_chirho} {}",
            pretty_chirho(&args_chirho[1])
        );
    }
    if name_chirho == "(# #)" {
        let components_chirho = args_chirho.iter().map(pretty_chirho).collect::<Vec<_>>();
        return format!("(# {} #)", components_chirho.join(","));
    }
    let mut term_chirho = qualified_chirho("", name_chirho);
    for arg_chirho in args_chirho {
        let argument_chirho = pretty_chirho(arg_chirho);
        if arg_chirho.variable_chirho() {
            write!(term_chirho, " {argument_chirho}").unwrap();
        } else {
            write!(term_chirho, " ({argument_chirho})").unwrap();
        }
    }
    term_chirho
}

fn arguments_chirho(mut ty_chirho: &ExprChirho) -> String {
    let mut args_chirho = Vec::new();
    while arrow_chirho(ty_chirho) {
        assert_eq!(ty_chirho.head_chirho, "->");
        args_chirho.push(format!("a{}", args_chirho.len() + 1));
        ty_chirho = &ty_chirho.args_chirho[1];
    }
    args_chirho.join(" ")
}

pub fn source_chirho(operations_chirho: &[DeclarationChirho]) -> String {
    let mut seen_chirho = BTreeSet::new();
    let mut names_chirho = Vec::new();
    let mut bodies_chirho = String::new();
    for op_chirho in operations_chirho
        .iter()
        .filter(|op_chirho| wanted_chirho(op_chirho))
    {
        constructors_chirho(&op_chirho.ty_chirho, &mut seen_chirho, &mut names_chirho);
        let occurrence_chirho = qualified_chirho("", &op_chirho.name_chirho);
        let original_chirho = qualified_chirho("GHC.Internal.Prim.", &op_chirho.name_chirho);
        let arguments_chirho = arguments_chirho(&op_chirho.ty_chirho);
        writeln!(bodies_chirho, "{{-# NOINLINE {occurrence_chirho} #-}}").unwrap();
        writeln!(
            bodies_chirho,
            "{occurrence_chirho} :: {}",
            pretty_chirho(&op_chirho.ty_chirho)
        )
        .unwrap();
        writeln!(
            bodies_chirho,
            "{occurrence_chirho} {arguments_chirho} = {original_chirho} {arguments_chirho}"
        )
        .unwrap();
    }
    let mut output_chirho = String::from(
        "-- | Users should not import this module.  It is GHC internal only.\n\
         -- Use \"GHC.Exts\" instead.\n\
         {-# LANGUAGE MagicHash, NoImplicitPrelude, UnboxedTuples #-}\n\
         {-# OPTIONS_GHC -Wno-deprecations -O0 -fno-do-eta-reduction #-}\n\
         module GHC.Internal.PrimopWrappers where\n\
         import qualified GHC.Internal.Prim\n\
         import GHC.Internal.Tuple ()\n",
    );
    writeln!(
        output_chirho,
        "import GHC.Internal.Prim ({})",
        names_chirho.join(", ")
    )
    .unwrap();
    output_chirho.push_str(&bodies_chirho);
    output_chirho
}
