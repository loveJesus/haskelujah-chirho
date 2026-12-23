// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Writes the parser: the tables as numbers of two bytes, and a Rust file with the type of
//! a value on the parser's stack, the number of each token, and a function for each
//! production.

use std::collections::BTreeSet;
use std::fmt::Write as _;

use crate::automaton_chirho::{ActionChirho, TablesChirho};
use crate::grammar_chirho::{GrammarChirho, ProductionChirho, SymbolChirho};

/// What an entry of the action table says, above the number it carries.
const REDUCE_CHIRHO: u16 = 0x4000;
const ACCEPT_CHIRHO: u16 = 0x8000;
const NOTHING_CHIRHO: u16 = u16::MAX;

pub fn emit_chirho(
    grammar_chirho: &GrammarChirho,
    tables_chirho: &TablesChirho,
) -> [(&'static str, Vec<u8>); 2] {
    [
        (
            "grammar_chirho.rs",
            code_chirho(grammar_chirho, tables_chirho).into_bytes(),
        ),
        ("grammar_chirho.bin", numbers_chirho(tables_chirho)),
    ]
}

/// For each state: its default, the number of its token entries and of its nonterminal
/// entries, then the entries, two numbers each.
fn numbers_chirho(tables_chirho: &TablesChirho) -> Vec<u8> {
    let small_chirho =
        |number_chirho: usize| u16::try_from(number_chirho).unwrap_or(NOTHING_CHIRHO);
    let mut numbers_chirho = vec![small_chirho(tables_chirho.states_chirho.len())];
    for state_chirho in &tables_chirho.states_chirho {
        numbers_chirho.push(
            state_chirho
                .default_chirho
                .map_or(NOTHING_CHIRHO, small_chirho),
        );
        numbers_chirho.push(small_chirho(state_chirho.actions_chirho.len()));
        numbers_chirho.push(small_chirho(state_chirho.gotos_chirho.len()));
        for (terminal_chirho, action_chirho) in &state_chirho.actions_chirho {
            numbers_chirho.push(small_chirho(*terminal_chirho));
            numbers_chirho.push(match action_chirho {
                ActionChirho::ShiftChirho(target_chirho) => small_chirho(*target_chirho),
                ActionChirho::ReduceChirho(production_chirho) => {
                    REDUCE_CHIRHO | small_chirho(*production_chirho)
                }
                ActionChirho::AcceptChirho => ACCEPT_CHIRHO,
            });
        }
        for (nonterminal_chirho, target_chirho) in &state_chirho.gotos_chirho {
            numbers_chirho.push(small_chirho(*nonterminal_chirho));
            numbers_chirho.push(small_chirho(*target_chirho));
        }
    }
    numbers_chirho
        .iter()
        .flat_map(|number_chirho| number_chirho.to_le_bytes())
        .collect()
}

fn code_chirho(grammar_chirho: &GrammarChirho, tables_chirho: &TablesChirho) -> String {
    let types_chirho: Vec<&str> = grammar_chirho
        .nonterminals_chirho
        .iter()
        .map(|nonterminal_chirho| nonterminal_chirho.type_chirho.as_str())
        .filter(|type_chirho| *type_chirho != "()")
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let mut out_chirho = String::new();
    let _ = writeln!(
        out_chirho,
        "pub const REDUCE_CHIRHO: u16 = {REDUCE_CHIRHO};\npub const ACCEPT_CHIRHO: u16 = {ACCEPT_CHIRHO};\npub const NOTHING_CHIRHO: u16 = {NOTHING_CHIRHO};\npub const ERROR_TERMINAL_CHIRHO: u16 = {};",
        GrammarChirho::ERROR_CHIRHO
    );
    // The values.
    out_chirho
        .push_str("pub enum ValueChirho {\n    EmptyChirho,\n    TokenChirho(TokenChirho),\n");
    for (index_chirho, type_chirho) in types_chirho.iter().enumerate() {
        let _ = writeln!(out_chirho, "    V{index_chirho}Chirho({type_chirho}),");
    }
    out_chirho.push_str("}\n");
    // Where the parser begins for each start symbol, and its value at the end. A symbol
    // without a value is in the tables and has nothing that begins it.
    for (start_chirho, state_chirho) in grammar_chirho
        .starts_chirho
        .iter()
        .zip(&tables_chirho.starts_chirho)
    {
        let nonterminal_chirho =
            &grammar_chirho.nonterminals_chirho[start_chirho.nonterminal_chirho];
        if nonterminal_chirho.type_chirho == "()" {
            continue;
        }
        let _ = writeln!(
            out_chirho,
            "pub const START_{0}_CHIRHO: u16 = {state_chirho};\npub fn value_{1}_chirho(value_chirho: ValueChirho) -> Option<{2}> {{\n    match value_chirho {{\n        ValueChirho::{3}(value_chirho) => Some(value_chirho),\n        _ => None,\n    }}\n}}",
            nonterminal_chirho.name_chirho.to_uppercase(),
            nonterminal_chirho.name_chirho,
            nonterminal_chirho.type_chirho,
            variant_chirho(&types_chirho, &nonterminal_chirho.type_chirho),
        );
    }
    // The tokens.
    out_chirho.push_str(
        "pub fn terminal_chirho(token_chirho: &TokenChirho) -> u16 {\n    match token_chirho {\n",
    );
    for (index_chirho, terminal_chirho) in
        grammar_chirho.terminals_chirho.iter().enumerate().skip(1)
    {
        let _ = writeln!(
            out_chirho,
            "        TokenChirho::{} => {index_chirho},",
            terminal_chirho.pattern_chirho.replace("$$", "_")
        );
    }
    out_chirho.push_str("        _ => NOTHING_CHIRHO,\n    }\n}\n");
    // The productions.
    let count_chirho = grammar_chirho.productions_chirho.len();
    let _ = writeln!(
        out_chirho,
        "type RuleFnChirho = fn(&mut PStateChirho<'_>, &mut StackChirho, SpanChirho) -> PResultChirho<ValueChirho>;\npub struct RuleChirho {{\n    pub left_chirho: u16,\n    pub length_chirho: u16,\n    pub run_chirho: RuleFnChirho,\n}}\npub static RULES_CHIRHO: [RuleChirho; {count_chirho}] = ["
    );
    for (index_chirho, production_chirho) in grammar_chirho.productions_chirho.iter().enumerate() {
        let _ = writeln!(
            out_chirho,
            "    RuleChirho {{ left_chirho: {}, length_chirho: {}, run_chirho: rule_{index_chirho}_chirho }},",
            production_chirho.left_chirho,
            production_chirho.right_chirho.len()
        );
    }
    out_chirho.push_str("];\n");
    for (index_chirho, production_chirho) in grammar_chirho.productions_chirho.iter().enumerate() {
        rule_chirho(
            &mut out_chirho,
            grammar_chirho,
            &types_chirho,
            index_chirho,
            production_chirho,
        );
    }
    out_chirho
}

fn variant_chirho(types_chirho: &[&str], type_chirho: &str) -> String {
    match types_chirho
        .iter()
        .position(|known_chirho| *known_chirho == type_chirho)
    {
        Some(index_chirho) => format!("V{index_chirho}Chirho"),
        None => "EmptyChirho".to_owned(),
    }
}

/// One production: its symbols come off the stack, the last first, and its action makes the
/// value of the whole.
fn rule_chirho(
    out_chirho: &mut String,
    grammar_chirho: &GrammarChirho,
    types_chirho: &[&str],
    index_chirho: usize,
    production_chirho: &ProductionChirho,
) {
    let action_chirho = &production_chirho.action_chirho;
    let (action_chirho, values_chirho, spans_chirho, whole_chirho) =
        translate_chirho(action_chirho);
    let state_chirho = if mentions_chirho(&action_chirho, "p_chirho") {
        "p_chirho"
    } else {
        "_"
    };
    let stack_chirho = if production_chirho.right_chirho.is_empty() {
        "_"
    } else {
        "stack_chirho"
    };
    let at_chirho = if whole_chirho { "at_chirho" } else { "_" };
    let _ = writeln!(
        out_chirho,
        "// {} ({})\nfn rule_{index_chirho}_chirho({state_chirho}: &mut PStateChirho<'_>, {stack_chirho}: &mut StackChirho, {at_chirho}: SpanChirho) -> PResultChirho<ValueChirho> {{",
        grammar_chirho.production_text_chirho(production_chirho),
        production_chirho.place_chirho
    );
    for (position_chirho, symbol_chirho) in production_chirho.right_chirho.iter().enumerate().rev()
    {
        let number_chirho = position_chirho + 1;
        let value_chirho = values_chirho.contains(&number_chirho);
        let span_chirho = spans_chirho.contains(&number_chirho);
        if !value_chirho && !span_chirho {
            let _ = writeln!(out_chirho, "    stack_chirho.pop();");
            continue;
        }
        let span_name_chirho = if span_chirho {
            format!("s{number_chirho}_chirho")
        } else {
            "_".to_owned()
        };
        let pattern_chirho = if !value_chirho {
            "_".to_owned()
        } else {
            match symbol_chirho {
                SymbolChirho::TerminalChirho(terminal_chirho) => format!(
                    "ValueChirho::TokenChirho(TokenChirho::{})",
                    grammar_chirho.terminals_chirho[*terminal_chirho]
                        .pattern_chirho
                        .replace("$$", &format!("v{number_chirho}_chirho"))
                ),
                SymbolChirho::NonterminalChirho(nonterminal_chirho) => format!(
                    "ValueChirho::{}(v{number_chirho}_chirho)",
                    variant_chirho(
                        types_chirho,
                        &grammar_chirho.nonterminals_chirho[*nonterminal_chirho].type_chirho
                    )
                ),
            }
        };
        let _ = writeln!(
            out_chirho,
            "    let Some(EntryChirho {{ span_chirho: {span_name_chirho}, value_chirho: {pattern_chirho}, .. }}) = stack_chirho.pop() else {{ return Err(ParseFailedChirho) }};"
        );
    }
    let type_chirho =
        &grammar_chirho.nonterminals_chirho[production_chirho.left_chirho].type_chirho;
    if type_chirho == "()" {
        if !action_chirho.is_empty() {
            let _ = writeln!(out_chirho, "    {action_chirho};");
        }
        out_chirho.push_str("    Ok(ValueChirho::EmptyChirho)\n}\n");
        return;
    }
    // Braces around a lone expression would be flagged.
    let body_chirho = if has_statements_chirho(&action_chirho) {
        format!("{{ {action_chirho} }}")
    } else {
        action_chirho
    };
    let _ = writeln!(
        out_chirho,
        "    let value_chirho: {type_chirho} = {body_chirho};\n    Ok(ValueChirho::{}(value_chirho))\n}}",
        variant_chirho(types_chirho, type_chirho)
    );
}

fn mentions_chirho(text_chirho: &str, name_chirho: &str) -> bool {
    text_chirho
        .match_indices(name_chirho)
        .any(|(index_chirho, _)| {
            !text_chirho[..index_chirho]
                .chars()
                .next_back()
                .is_some_and(|c_chirho| c_chirho.is_alphanumeric() || c_chirho == '_')
        })
}

/// Whether a semicolon stands outside every bracket.
fn has_statements_chirho(action_chirho: &str) -> bool {
    let mut depth_chirho = 0_i32;
    action_chirho.chars().any(|c_chirho| {
        match c_chirho {
            '(' | '[' | '{' => depth_chirho += 1,
            ')' | ']' | '}' => depth_chirho -= 1,
            _ => {}
        }
        c_chirho == ';' && depth_chirho == 0
    })
}

/// Turns `$1`, `@1` and `@$` into Rust names, and says which were used.
fn translate_chirho(action_chirho: &str) -> (String, BTreeSet<usize>, BTreeSet<usize>, bool) {
    let mut text_chirho = String::new();
    let mut values_chirho = BTreeSet::new();
    let mut spans_chirho = BTreeSet::new();
    let mut whole_chirho = false;
    let mut rest_chirho = action_chirho;
    while let Some(index_chirho) = rest_chirho.find(['$', '@']) {
        text_chirho.push_str(&rest_chirho[..index_chirho]);
        let mark_chirho = &rest_chirho[index_chirho..=index_chirho];
        rest_chirho = &rest_chirho[index_chirho + 1..];
        let digits_chirho = rest_chirho
            .find(|c_chirho: char| !c_chirho.is_ascii_digit())
            .unwrap_or(rest_chirho.len());
        if mark_chirho == "@" && rest_chirho.starts_with('$') {
            whole_chirho = true;
            text_chirho.push_str("at_chirho");
            rest_chirho = &rest_chirho[1..];
        } else if let Ok(number_chirho) = rest_chirho[..digits_chirho].parse::<usize>() {
            let kind_chirho = if mark_chirho == "$" {
                values_chirho.insert(number_chirho);
                "v"
            } else {
                spans_chirho.insert(number_chirho);
                "s"
            };
            let _ = write!(text_chirho, "{kind_chirho}{number_chirho}_chirho");
            rest_chirho = &rest_chirho[digits_chirho..];
        } else {
            text_chirho.push_str(mark_chirho);
        }
    }
    text_chirho.push_str(rest_chirho);
    (text_chirho, values_chirho, spans_chirho, whole_chirho)
}
