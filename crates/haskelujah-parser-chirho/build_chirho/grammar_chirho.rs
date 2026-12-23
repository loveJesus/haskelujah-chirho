// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Reads grammar files. They are written as GHC writes `Parser.y`, for the parser generator
//! Happy, with Rust in the braces:
//!
//! ```text
//! %token  'let'  { ITletChirho }      VARID { ITvaridChirho($$) }
//! %start  module      %partial header
//! name :: { Type }
//!     : 'let' other     { action }
//!     | other %shift    { action }
//! ```
//!
//! In an action `$1` is the value of the first symbol (of a token: what stands where the
//! declaration says `$$`), `@1` its place, `@$` the place of the whole production, and
//! `p_chirho` the parser's state; `?` leaves the action when something failed. A name may
//! take parameters, `alts(PATS)`, which stand for symbols: each use with another argument
//! is a nonterminal of its own.

use std::collections::HashMap;

/// A terminal: 0 is Happy's `error`, the last is the end of the input.
pub struct TerminalChirho {
    pub name_chirho: String,
    /// The token as a Rust pattern, with `$$` where its value is.
    pub pattern_chirho: String,
}

pub struct NonterminalChirho {
    pub name_chirho: String,
    pub type_chirho: String,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum SymbolChirho {
    TerminalChirho(usize),
    NonterminalChirho(usize),
}

pub struct ProductionChirho {
    pub left_chirho: usize,
    pub right_chirho: Vec<SymbolChirho>,
    pub shift_chirho: bool,
    pub action_chirho: String,
    /// File and line, for messages.
    pub place_chirho: String,
}

pub struct StartChirho {
    pub nonterminal_chirho: usize,
    /// Happy's `%partial`: the parser stops as soon as the symbol is read.
    pub partial_chirho: bool,
}

pub struct GrammarChirho {
    pub terminals_chirho: Vec<TerminalChirho>,
    pub nonterminals_chirho: Vec<NonterminalChirho>,
    pub productions_chirho: Vec<ProductionChirho>,
    pub starts_chirho: Vec<StartChirho>,
}

impl GrammarChirho {
    pub const ERROR_CHIRHO: usize = 0;

    pub fn end_chirho(&self) -> usize {
        self.terminals_chirho.len() - 1
    }

    pub fn symbol_name_chirho(&self, symbol_chirho: SymbolChirho) -> &str {
        match symbol_chirho {
            SymbolChirho::TerminalChirho(index_chirho) => {
                &self.terminals_chirho[index_chirho].name_chirho
            }
            SymbolChirho::NonterminalChirho(index_chirho) => {
                &self.nonterminals_chirho[index_chirho].name_chirho
            }
        }
    }

    /// `name: symbol symbol %shift`.
    pub fn production_text_chirho(&self, production_chirho: &ProductionChirho) -> String {
        let mut text_chirho = format!(
            "{}:",
            self.nonterminals_chirho[production_chirho.left_chirho].name_chirho
        );
        for symbol_chirho in &production_chirho.right_chirho {
            text_chirho.push(' ');
            text_chirho.push_str(self.symbol_name_chirho(*symbol_chirho));
        }
        if production_chirho.shift_chirho {
            text_chirho.push_str(" %shift");
        }
        text_chirho
    }
}

#[derive(Clone, PartialEq, Debug)]
enum LexemeChirho {
    /// A name, or a terminal in single quotes with its quotes.
    WordChirho(String),
    /// `%token` and the like.
    DirectiveChirho(String),
    /// `::`, `:`, `|`, `(`, `)`, `,`.
    MarkChirho(&'static str),
    BlockChirho(String),
}

struct PlacedChirho {
    lexeme_chirho: LexemeChirho,
    line_chirho: usize,
}

/// A symbol as a rule writes it, before its arguments are known.
#[derive(Clone, Debug)]
struct UseChirho {
    name_chirho: String,
    arguments_chirho: Vec<UseChirho>,
}

struct RuleChirho {
    parameters_chirho: Vec<String>,
    type_chirho: String,
    alternatives_chirho: Vec<AlternativeChirho>,
}

struct AlternativeChirho {
    symbols_chirho: Vec<UseChirho>,
    shift_chirho: bool,
    action_chirho: String,
    place_chirho: String,
}

pub fn read_chirho(files_chirho: &[(String, String)]) -> Result<GrammarChirho, String> {
    let mut source_chirho = SourceChirho::default();
    for (path_chirho, text_chirho) in files_chirho {
        let lexemes_chirho = lexemes_chirho(path_chirho, text_chirho)?;
        source_chirho.file_chirho(path_chirho, &lexemes_chirho)?;
    }
    source_chirho.expand_chirho()
}

#[derive(Default)]
struct SourceChirho {
    terminals_chirho: Vec<TerminalChirho>,
    starts_chirho: Vec<(String, bool)>,
    rules_chirho: HashMap<String, RuleChirho>,
}

impl SourceChirho {
    fn file_chirho(
        &mut self,
        path_chirho: &str,
        lexemes_chirho: &[PlacedChirho],
    ) -> Result<(), String> {
        let mut at_chirho = 0;
        let fault_chirho = |at_chirho: usize, text_chirho: &str| {
            let line_chirho = lexemes_chirho
                .get(at_chirho)
                .or(lexemes_chirho.last())
                .map_or(0, |placed_chirho| placed_chirho.line_chirho);
            format!("{path_chirho}:{line_chirho}: {text_chirho}")
        };
        let get_chirho = |at_chirho: usize| {
            lexemes_chirho
                .get(at_chirho)
                .map(|placed_chirho| &placed_chirho.lexeme_chirho)
        };
        while let Some(lexeme_chirho) = get_chirho(at_chirho) {
            at_chirho += 1;
            match lexeme_chirho {
                LexemeChirho::DirectiveChirho(name_chirho) if name_chirho == "token" => {
                    while let (
                        Some(LexemeChirho::WordChirho(name_chirho)),
                        Some(LexemeChirho::BlockChirho(pattern_chirho)),
                    ) = (get_chirho(at_chirho), get_chirho(at_chirho + 1))
                    {
                        self.terminals_chirho.push(TerminalChirho {
                            name_chirho: name_chirho.clone(),
                            pattern_chirho: pattern_chirho.trim().to_owned(),
                        });
                        at_chirho += 2;
                    }
                }
                LexemeChirho::DirectiveChirho(name_chirho)
                    if name_chirho == "start" || name_chirho == "partial" =>
                {
                    let Some(LexemeChirho::WordChirho(symbol_chirho)) = get_chirho(at_chirho)
                    else {
                        return Err(fault_chirho(at_chirho, "a start symbol is expected"));
                    };
                    self.starts_chirho
                        .push((symbol_chirho.clone(), name_chirho == "partial"));
                    at_chirho += 1;
                }
                LexemeChirho::WordChirho(name_chirho) => {
                    let mut parameters_chirho = Vec::new();
                    if get_chirho(at_chirho) == Some(&LexemeChirho::MarkChirho("(")) {
                        at_chirho += 1;
                        loop {
                            match get_chirho(at_chirho) {
                                Some(LexemeChirho::WordChirho(parameter_chirho)) => {
                                    parameters_chirho.push(parameter_chirho.clone());
                                }
                                Some(LexemeChirho::MarkChirho(",")) => {}
                                Some(LexemeChirho::MarkChirho(")")) => break,
                                _ => {
                                    return Err(fault_chirho(at_chirho, "a parameter is expected"));
                                }
                            }
                            at_chirho += 1;
                        }
                        at_chirho += 1;
                    }
                    let (
                        Some(LexemeChirho::MarkChirho("::")),
                        Some(LexemeChirho::BlockChirho(type_chirho)),
                    ) = (get_chirho(at_chirho), get_chirho(at_chirho + 1))
                    else {
                        return Err(fault_chirho(
                            at_chirho,
                            &format!("`{name_chirho}` needs `:: {{ type }}`"),
                        ));
                    };
                    at_chirho += 2;
                    let mut alternatives_chirho = Vec::new();
                    while matches!(
                        get_chirho(at_chirho),
                        Some(LexemeChirho::MarkChirho(":" | "|"))
                    ) {
                        at_chirho += 1;
                        let start_chirho = at_chirho;
                        let mut symbols_chirho = Vec::new();
                        let mut shift_chirho = false;
                        let action_chirho = loop {
                            match get_chirho(at_chirho) {
                                Some(LexemeChirho::BlockChirho(action_chirho)) => {
                                    at_chirho += 1;
                                    break action_chirho.trim().to_owned();
                                }
                                Some(LexemeChirho::DirectiveChirho(word_chirho))
                                    if word_chirho == "shift" =>
                                {
                                    shift_chirho = true;
                                    at_chirho += 1;
                                }
                                Some(LexemeChirho::WordChirho(_)) => {
                                    symbols_chirho.push(
                                        use_chirho(lexemes_chirho, &mut at_chirho).map_err(
                                            |text_chirho| fault_chirho(at_chirho, &text_chirho),
                                        )?,
                                    );
                                }
                                _ => {
                                    return Err(fault_chirho(
                                        at_chirho,
                                        "a symbol or an action is expected",
                                    ));
                                }
                            }
                        };
                        alternatives_chirho.push(AlternativeChirho {
                            symbols_chirho,
                            shift_chirho,
                            action_chirho,
                            place_chirho: format!(
                                "{path_chirho}:{}",
                                lexemes_chirho[start_chirho].line_chirho
                            ),
                        });
                    }
                    let rule_chirho = RuleChirho {
                        parameters_chirho,
                        type_chirho: type_chirho.split_whitespace().collect::<Vec<_>>().join(" "),
                        alternatives_chirho,
                    };
                    if self
                        .rules_chirho
                        .insert(name_chirho.clone(), rule_chirho)
                        .is_some()
                    {
                        return Err(fault_chirho(
                            at_chirho - 1,
                            &format!("`{name_chirho}` is defined twice"),
                        ));
                    }
                }
                _ => return Err(fault_chirho(at_chirho - 1, "a definition is expected")),
            }
        }
        Ok(())
    }

    /// Makes the nonterminals that the start symbols reach, one for each set of arguments.
    fn expand_chirho(self) -> Result<GrammarChirho, String> {
        let mut terminals_chirho = vec![TerminalChirho {
            name_chirho: "error".to_owned(),
            pattern_chirho: String::new(),
        }];
        terminals_chirho.extend(self.terminals_chirho);
        terminals_chirho.push(TerminalChirho {
            name_chirho: "%eof".to_owned(),
            pattern_chirho: "ITeofChirho".to_owned(),
        });
        let terminal_indices_chirho: HashMap<String, usize> = terminals_chirho
            .iter()
            .enumerate()
            .map(|(index_chirho, terminal_chirho)| {
                (terminal_chirho.name_chirho.clone(), index_chirho)
            })
            .collect();
        let mut expansion_chirho = ExpansionChirho {
            rules_chirho: &self.rules_chirho,
            terminals_chirho: &terminal_indices_chirho,
            indices_chirho: HashMap::new(),
            waiting_chirho: Vec::new(),
        };
        let mut starts_chirho = Vec::new();
        for (name_chirho, partial_chirho) in &self.starts_chirho {
            let start_chirho = UseChirho {
                name_chirho: name_chirho.clone(),
                arguments_chirho: Vec::new(),
            };
            match expansion_chirho.symbol_chirho(&start_chirho)? {
                SymbolChirho::NonterminalChirho(nonterminal_chirho) => {
                    starts_chirho.push(StartChirho {
                        nonterminal_chirho,
                        partial_chirho: *partial_chirho,
                    });
                }
                SymbolChirho::TerminalChirho(_) => {
                    return Err(format!("the start symbol `{name_chirho}` is a token"));
                }
            }
        }
        let mut nonterminals_chirho = Vec::new();
        let mut productions_chirho = Vec::new();
        let mut done_chirho = 0;
        while done_chirho < expansion_chirho.waiting_chirho.len() {
            let use_chirho = expansion_chirho.waiting_chirho[done_chirho].clone();
            let rule_chirho = &self.rules_chirho[&use_chirho.name_chirho];
            if rule_chirho.parameters_chirho.len() != use_chirho.arguments_chirho.len() {
                return Err(format!(
                    "`{}` takes {} parameters",
                    use_chirho.name_chirho,
                    rule_chirho.parameters_chirho.len()
                ));
            }
            let environment_chirho: HashMap<&str, &UseChirho> = rule_chirho
                .parameters_chirho
                .iter()
                .map(String::as_str)
                .zip(&use_chirho.arguments_chirho)
                .collect();
            nonterminals_chirho.push(NonterminalChirho {
                name_chirho: text_of_chirho(&use_chirho),
                type_chirho: rule_chirho.type_chirho.clone(),
            });
            for alternative_chirho in &rule_chirho.alternatives_chirho {
                let right_chirho = alternative_chirho
                    .symbols_chirho
                    .iter()
                    .map(|symbol_chirho| {
                        expansion_chirho
                            .symbol_chirho(&substitute_chirho(symbol_chirho, &environment_chirho))
                            .map_err(|text_chirho| {
                                format!("{}: {text_chirho}", alternative_chirho.place_chirho)
                            })
                    })
                    .collect::<Result<Vec<_>, _>>()?;
                productions_chirho.push(ProductionChirho {
                    left_chirho: done_chirho,
                    right_chirho,
                    shift_chirho: alternative_chirho.shift_chirho,
                    action_chirho: alternative_chirho.action_chirho.clone(),
                    place_chirho: alternative_chirho.place_chirho.clone(),
                });
            }
            done_chirho += 1;
        }
        let unused_chirho: Vec<&str> = self
            .rules_chirho
            .keys()
            .filter(|name_chirho| {
                !expansion_chirho
                    .waiting_chirho
                    .iter()
                    .any(|use_chirho| use_chirho.name_chirho == **name_chirho)
            })
            .map(String::as_str)
            .collect();
        if !unused_chirho.is_empty() {
            return Err(format!("nothing uses {}", unused_chirho.join(", ")));
        }
        Ok(GrammarChirho {
            terminals_chirho,
            nonterminals_chirho,
            productions_chirho,
            starts_chirho,
        })
    }
}

struct ExpansionChirho<'a> {
    rules_chirho: &'a HashMap<String, RuleChirho>,
    terminals_chirho: &'a HashMap<String, usize>,
    indices_chirho: HashMap<String, usize>,
    /// The nonterminals in the order they were met, which is their numbering.
    waiting_chirho: Vec<UseChirho>,
}

impl ExpansionChirho<'_> {
    fn symbol_chirho(&mut self, use_chirho: &UseChirho) -> Result<SymbolChirho, String> {
        if let Some(index_chirho) = self.terminals_chirho.get(&use_chirho.name_chirho) {
            return Ok(SymbolChirho::TerminalChirho(*index_chirho));
        }
        if !self.rules_chirho.contains_key(&use_chirho.name_chirho) {
            return Err(format!("nothing defines `{}`", use_chirho.name_chirho));
        }
        let text_chirho = text_of_chirho(use_chirho);
        if let Some(index_chirho) = self.indices_chirho.get(&text_chirho) {
            return Ok(SymbolChirho::NonterminalChirho(*index_chirho));
        }
        let index_chirho = self.waiting_chirho.len();
        self.indices_chirho.insert(text_chirho, index_chirho);
        self.waiting_chirho.push(use_chirho.clone());
        Ok(SymbolChirho::NonterminalChirho(index_chirho))
    }
}

fn substitute_chirho(
    use_chirho: &UseChirho,
    environment_chirho: &HashMap<&str, &UseChirho>,
) -> UseChirho {
    if use_chirho.arguments_chirho.is_empty()
        && let Some(value_chirho) = environment_chirho.get(use_chirho.name_chirho.as_str())
    {
        return (*value_chirho).clone();
    }
    UseChirho {
        name_chirho: use_chirho.name_chirho.clone(),
        arguments_chirho: use_chirho
            .arguments_chirho
            .iter()
            .map(|argument_chirho| substitute_chirho(argument_chirho, environment_chirho))
            .collect(),
    }
}

fn text_of_chirho(use_chirho: &UseChirho) -> String {
    if use_chirho.arguments_chirho.is_empty() {
        return use_chirho.name_chirho.clone();
    }
    let arguments_chirho: Vec<String> = use_chirho
        .arguments_chirho
        .iter()
        .map(text_of_chirho)
        .collect();
    format!("{}({})", use_chirho.name_chirho, arguments_chirho.join(","))
}

fn use_chirho(lexemes_chirho: &[PlacedChirho], at_chirho: &mut usize) -> Result<UseChirho, String> {
    let get_chirho = |at_chirho: usize| {
        lexemes_chirho
            .get(at_chirho)
            .map(|placed_chirho| &placed_chirho.lexeme_chirho)
    };
    let Some(LexemeChirho::WordChirho(name_chirho)) = get_chirho(*at_chirho) else {
        return Err("a symbol is expected".to_owned());
    };
    *at_chirho += 1;
    let mut arguments_chirho = Vec::new();
    if get_chirho(*at_chirho) == Some(&LexemeChirho::MarkChirho("(")) {
        loop {
            *at_chirho += 1;
            arguments_chirho.push(use_chirho(lexemes_chirho, at_chirho)?);
            match get_chirho(*at_chirho) {
                Some(LexemeChirho::MarkChirho(",")) => {}
                Some(LexemeChirho::MarkChirho(")")) => break,
                _ => return Err("`)` is expected".to_owned()),
            }
        }
        *at_chirho += 1;
    }
    Ok(UseChirho {
        name_chirho: name_chirho.clone(),
        arguments_chirho,
    })
}

fn lexemes_chirho(path_chirho: &str, text_chirho: &str) -> Result<Vec<PlacedChirho>, String> {
    let characters_chirho: Vec<char> = text_chirho.chars().collect();
    let mut lexemes_chirho = Vec::new();
    let mut line_chirho = 1;
    let mut at_chirho = 0;
    while let Some(first_chirho) = characters_chirho.get(at_chirho) {
        let next_chirho = characters_chirho.get(at_chirho + 1);
        let start_line_chirho = line_chirho;
        let word_end_chirho = |from_chirho: usize| {
            characters_chirho[from_chirho..]
                .iter()
                .position(|c_chirho| !(c_chirho.is_alphanumeric() || *c_chirho == '_'))
                .map_or(characters_chirho.len(), |length_chirho| {
                    from_chirho + length_chirho
                })
        };
        let lexeme_chirho = match first_chirho {
            '\n' => {
                line_chirho += 1;
                at_chirho += 1;
                continue;
            }
            c_chirho if c_chirho.is_whitespace() => {
                at_chirho += 1;
                continue;
            }
            '-' if next_chirho == Some(&'-') => {
                while characters_chirho
                    .get(at_chirho)
                    .is_some_and(|c_chirho| *c_chirho != '\n')
                {
                    at_chirho += 1;
                }
                continue;
            }
            ':' if next_chirho == Some(&':') => {
                at_chirho += 2;
                LexemeChirho::MarkChirho("::")
            }
            ':' | '|' | '(' | ')' | ',' => {
                at_chirho += 1;
                LexemeChirho::MarkChirho(match first_chirho {
                    ':' => ":",
                    '|' => "|",
                    '(' => "(",
                    ')' => ")",
                    _ => ",",
                })
            }
            '%' => {
                let end_chirho = word_end_chirho(at_chirho + 1);
                let name_chirho = characters_chirho[at_chirho + 1..end_chirho]
                    .iter()
                    .collect();
                at_chirho = end_chirho;
                LexemeChirho::DirectiveChirho(name_chirho)
            }
            '\'' => {
                let end_chirho = characters_chirho[at_chirho + 1..]
                    .iter()
                    .position(|c_chirho| *c_chirho == '\'')
                    .map(|length_chirho| at_chirho + length_chirho + 2)
                    .ok_or_else(|| {
                        format!("{path_chirho}:{line_chirho}: a token without an end")
                    })?;
                let name_chirho = characters_chirho[at_chirho..end_chirho].iter().collect();
                at_chirho = end_chirho;
                LexemeChirho::WordChirho(name_chirho)
            }
            '{' => {
                let end_chirho =
                    block_end_chirho(&characters_chirho, at_chirho).ok_or_else(|| {
                        format!("{path_chirho}:{line_chirho}: a block without an end")
                    })?;
                let block_chirho: String = characters_chirho[at_chirho + 1..end_chirho]
                    .iter()
                    .collect();
                line_chirho += block_chirho.matches('\n').count();
                at_chirho = end_chirho + 1;
                LexemeChirho::BlockChirho(block_chirho)
            }
            c_chirho if c_chirho.is_alphanumeric() || *c_chirho == '_' => {
                let end_chirho = word_end_chirho(at_chirho);
                let name_chirho = characters_chirho[at_chirho..end_chirho].iter().collect();
                at_chirho = end_chirho;
                LexemeChirho::WordChirho(name_chirho)
            }
            c_chirho => {
                return Err(format!(
                    "{path_chirho}:{line_chirho}: unexpected {c_chirho:?}"
                ));
            }
        };
        lexemes_chirho.push(PlacedChirho {
            lexeme_chirho,
            line_chirho: start_line_chirho,
        });
    }
    Ok(lexemes_chirho)
}

/// Where the braces that open at `start_chirho` close, past the strings, characters and
/// comments of the Rust between them.
fn block_end_chirho(characters_chirho: &[char], start_chirho: usize) -> Option<usize> {
    let mut depth_chirho = 0_usize;
    let mut at_chirho = start_chirho;
    loop {
        let next_chirho = characters_chirho.get(at_chirho + 1);
        match characters_chirho.get(at_chirho)? {
            '{' => depth_chirho += 1,
            '}' => {
                depth_chirho -= 1;
                if depth_chirho == 0 {
                    return Some(at_chirho);
                }
            }
            '"' => {
                at_chirho += 1;
                while *characters_chirho.get(at_chirho)? != '"' {
                    at_chirho += if characters_chirho[at_chirho] == '\\' {
                        2
                    } else {
                        1
                    };
                }
            }
            '\'' if next_chirho == Some(&'\\') => {
                at_chirho += 3;
                while *characters_chirho.get(at_chirho)? != '\'' {
                    at_chirho += 1;
                }
            }
            '\'' if characters_chirho.get(at_chirho + 2) == Some(&'\'') => at_chirho += 2,
            '/' if next_chirho == Some(&'/') => {
                while *characters_chirho.get(at_chirho)? != '\n' {
                    at_chirho += 1;
                }
            }
            _ => {}
        }
        at_chirho += 1;
    }
}
