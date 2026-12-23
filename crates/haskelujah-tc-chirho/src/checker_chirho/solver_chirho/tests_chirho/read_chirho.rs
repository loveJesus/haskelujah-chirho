// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! The file of cases, and types as text.
//! workflow: next-pipeline-chirho/front-end-chirho/constraint-solver-chirho

use std::iter::Peekable;
use std::vec::IntoIter;

/// The imports, the extensions of every case, and the cases.
pub struct FileChirho<'t> {
    pub imports_chirho: Vec<&'t str>,
    pub always_chirho: Vec<&'t str>,
    pub cases_chirho: Vec<CaseChirho<'t>>,
}

pub struct CaseChirho<'t> {
    pub title_chirho: &'t str,
    pub flags_chirho: Vec<&'t str>,
    pub items_chirho: Vec<ItemChirho<'t>>,
}

/// A line, its number, and the lines indented below it.
#[derive(Debug)]
pub struct ItemChirho<'t> {
    pub place_chirho: usize,
    pub text_chirho: &'t str,
    pub below_chirho: Vec<ItemChirho<'t>>,
}

impl<'t> FileChirho<'t> {
    pub fn read_chirho(source_chirho: &'t str) -> Self {
        let mut imports_chirho = Vec::new();
        let mut always_chirho = Vec::new();
        let mut cases_chirho: Vec<(CaseChirho<'t>, Vec<(usize, &str)>)> = Vec::new();
        for (index_chirho, line_chirho) in source_chirho.lines().enumerate() {
            if line_chirho.trim().is_empty() || line_chirho.starts_with("--") {
                continue;
            }
            if let Some(title_chirho) = line_chirho.strip_prefix("# ") {
                cases_chirho.push((
                    CaseChirho {
                        title_chirho,
                        flags_chirho: Vec::new(),
                        items_chirho: Vec::new(),
                    },
                    Vec::new(),
                ));
            } else if let Some(flags_chirho) = line_chirho.strip_prefix("with ") {
                match cases_chirho.last_mut() {
                    Some((case_chirho, _)) => case_chirho
                        .flags_chirho
                        .extend(flags_chirho.split_whitespace()),
                    None => always_chirho.extend(flags_chirho.split_whitespace()),
                }
            } else if let Some((_, lines_chirho)) = cases_chirho.last_mut() {
                lines_chirho.push((index_chirho + 1, line_chirho));
            } else if let Some(module_chirho) = line_chirho.strip_prefix("import ") {
                imports_chirho.push(module_chirho);
            }
        }
        let cases_chirho = cases_chirho
            .into_iter()
            .map(|(case_chirho, lines_chirho)| CaseChirho {
                items_chirho: tree_chirho(&lines_chirho),
                ..case_chirho
            })
            .collect();
        Self {
            imports_chirho,
            always_chirho,
            cases_chirho,
        }
    }
}

fn tree_chirho<'t>(lines_chirho: &[(usize, &'t str)]) -> Vec<ItemChirho<'t>> {
    let depth_chirho = |line_chirho: &str| line_chirho.len() - line_chirho.trim_start().len();
    let Some(((place_chirho, line_chirho), more_chirho)) = lines_chirho.split_first() else {
        return Vec::new();
    };
    let inner_chirho = more_chirho
        .iter()
        .take_while(|(_, below_chirho)| depth_chirho(below_chirho) > depth_chirho(line_chirho))
        .count();
    let mut items_chirho = vec![ItemChirho {
        place_chirho: *place_chirho,
        text_chirho: line_chirho.trim(),
        below_chirho: tree_chirho(&more_chirho[..inner_chirho]),
    }];
    items_chirho.extend(tree_chirho(&more_chirho[inner_chirho..]));
    items_chirho
}

/// A type as it is written.
#[derive(Clone, Debug)]
#[allow(
    clippy::enum_variant_names,
    reason = "every variant carries the project's Chirho suffix"
)]
pub enum TermChirho {
    NameChirho(String),
    /// `'True`.
    PromotedChirho(String),
    NumberChirho(u64),
    TextChirho(String),
    CharacterChirho(char),
    ApplyChirho(Box<TermChirho>, Box<TermChirho>),
    ListChirho(Box<TermChirho>),
    TupleChirho(Vec<TermChirho>),
    /// The multiplicity, if it is written, the argument and the result.
    FunctionChirho(Option<Box<TermChirho>>, Box<TermChirho>, Box<TermChirho>),
    ContextChirho(Vec<TermChirho>, Box<TermChirho>),
    /// Whether the variables are to be given, those, and the body.
    QuantifiedChirho(bool, Vec<TermChirho>, Box<TermChirho>),
    /// `?x :: t`.
    ParameterChirho(String, Box<TermChirho>),
    /// `(t :: k)`.
    SignatureChirho(Box<TermChirho>, Box<TermChirho>),
}

impl TermChirho {
    pub fn read_chirho(text_chirho: &str) -> Self {
        let mut reader_chirho = ReaderChirho::new_chirho(text_chirho);
        let term_chirho = reader_chirho.term_chirho();
        assert!(
            reader_chirho.is_done_chirho(),
            "more than a type: {text_chirho}"
        );
        term_chirho
    }

    /// The function and the arguments of an application.
    pub fn split_chirho(&self) -> (&Self, Vec<&Self>) {
        let mut function_chirho = self;
        let mut arguments_chirho = Vec::new();
        while let Self::ApplyChirho(inner_chirho, argument_chirho) = function_chirho {
            arguments_chirho.push(&**argument_chirho);
            function_chirho = inner_chirho;
        }
        arguments_chirho.reverse();
        (function_chirho, arguments_chirho)
    }

    /// The type variables in the order they come, without those that are bound within.
    pub fn free_vars_chirho(&self) -> Vec<String> {
        let mut found_chirho = Vec::new();
        self.add_free_vars_chirho(&mut Vec::new(), &mut found_chirho);
        found_chirho
    }

    fn add_free_vars_chirho(&self, bound_chirho: &mut Vec<String>, found_chirho: &mut Vec<String>) {
        match self {
            Self::NameChirho(name_chirho) => {
                if name_chirho.starts_with(char::is_lowercase)
                    && !bound_chirho.contains(name_chirho)
                    && !found_chirho.contains(name_chirho)
                {
                    found_chirho.push(name_chirho.clone());
                }
            }
            Self::PromotedChirho(_)
            | Self::NumberChirho(_)
            | Self::TextChirho(_)
            | Self::CharacterChirho(_) => {}
            Self::ApplyChirho(first_chirho, second_chirho)
            | Self::SignatureChirho(first_chirho, second_chirho) => {
                first_chirho.add_free_vars_chirho(bound_chirho, found_chirho);
                second_chirho.add_free_vars_chirho(bound_chirho, found_chirho);
            }
            Self::ListChirho(inner_chirho) | Self::ParameterChirho(_, inner_chirho) => {
                inner_chirho.add_free_vars_chirho(bound_chirho, found_chirho)
            }
            Self::TupleChirho(parts_chirho) => {
                for part_chirho in parts_chirho {
                    part_chirho.add_free_vars_chirho(bound_chirho, found_chirho);
                }
            }
            Self::FunctionChirho(mult_chirho, argument_chirho, result_chirho) => {
                for part_chirho in mult_chirho.iter().chain([argument_chirho, result_chirho]) {
                    part_chirho.add_free_vars_chirho(bound_chirho, found_chirho);
                }
            }
            Self::ContextChirho(context_chirho, body_chirho) => {
                for part_chirho in context_chirho.iter().chain([&**body_chirho]) {
                    part_chirho.add_free_vars_chirho(bound_chirho, found_chirho);
                }
            }
            Self::QuantifiedChirho(_, binders_chirho, body_chirho) => {
                let outside_chirho = bound_chirho.len();
                for binder_chirho in binders_chirho {
                    let (name_chirho, kind_chirho) = binder_chirho.binder_chirho();
                    if let Some(kind_chirho) = kind_chirho {
                        kind_chirho.add_free_vars_chirho(bound_chirho, found_chirho);
                    }
                    bound_chirho.push(name_chirho.to_owned());
                }
                body_chirho.add_free_vars_chirho(bound_chirho, found_chirho);
                bound_chirho.truncate(outside_chirho);
            }
        }
    }

    /// A variable where it is bound, and its kind if that is written.
    pub fn binder_chirho(&self) -> (&str, Option<&Self>) {
        match self {
            Self::NameChirho(name_chirho) => (name_chirho, None),
            Self::SignatureChirho(name_chirho, kind_chirho) => {
                (name_chirho.binder_chirho().0, Some(kind_chirho))
            }
            _ => panic!("{self:?} binds no variable"),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
#[allow(
    clippy::enum_variant_names,
    reason = "every variant carries the project's Chirho suffix"
)]
enum TokenChirho {
    WordChirho(String),
    SymbolChirho(String),
    TickChirho(String),
    NumberChirho(u64),
    TextChirho(String),
    CharacterChirho(char),
    BracketChirho(char),
}

pub struct ReaderChirho {
    tokens_chirho: Peekable<IntoIter<TokenChirho>>,
}

fn tokens_chirho(text_chirho: &str) -> Vec<TokenChirho> {
    let is_word_chirho = |letter_chirho: &char| {
        letter_chirho.is_alphanumeric() || matches!(letter_chirho, '_' | '\'' | '#')
    };
    let is_symbol_chirho = |letter_chirho: &char| "!%&*+./<=>?@\\^|-~:$".contains(*letter_chirho);
    let mut tokens_chirho = Vec::new();
    let mut rest_chirho = text_chirho.chars().peekable();
    while let Some(letter_chirho) = rest_chirho.peek().copied() {
        let word_chirho = |rest_chirho: &mut Peekable<std::str::Chars<'_>>,
                           is_chirho: &dyn Fn(&char) -> bool| {
            let mut word_chirho = String::new();
            while let Some(letter_chirho) = rest_chirho.next_if(is_chirho) {
                word_chirho.push(letter_chirho);
            }
            word_chirho
        };
        if letter_chirho.is_whitespace() {
            rest_chirho.next();
        } else if letter_chirho.is_ascii_digit() {
            let digits_chirho = word_chirho(&mut rest_chirho, &|letter_chirho: &char| {
                letter_chirho.is_ascii_digit()
            });
            tokens_chirho.push(TokenChirho::NumberChirho(digits_chirho.parse().unwrap()));
        } else if letter_chirho == '"' {
            rest_chirho.next();
            tokens_chirho.push(TokenChirho::TextChirho(word_chirho(
                &mut rest_chirho,
                &|letter_chirho: &char| *letter_chirho != '"',
            )));
            rest_chirho.next();
        } else if letter_chirho == '\'' {
            rest_chirho.next();
            let inner_chirho = word_chirho(&mut rest_chirho, &is_word_chirho);
            tokens_chirho.push(match inner_chirho.strip_suffix('\'') {
                Some(character_chirho) if character_chirho.chars().count() == 1 => {
                    TokenChirho::CharacterChirho(character_chirho.chars().next().unwrap())
                }
                _ => TokenChirho::TickChirho(inner_chirho),
            });
        } else if is_word_chirho(&letter_chirho) {
            tokens_chirho.push(TokenChirho::WordChirho(word_chirho(
                &mut rest_chirho,
                &is_word_chirho,
            )));
        } else if is_symbol_chirho(&letter_chirho) {
            tokens_chirho.push(TokenChirho::SymbolChirho(word_chirho(
                &mut rest_chirho,
                &is_symbol_chirho,
            )));
        } else {
            rest_chirho.next();
            tokens_chirho.push(TokenChirho::BracketChirho(letter_chirho));
        }
    }
    tokens_chirho
}

impl ReaderChirho {
    pub fn new_chirho(text_chirho: &str) -> Self {
        Self {
            tokens_chirho: tokens_chirho(text_chirho).into_iter().peekable(),
        }
    }

    pub fn is_done_chirho(&mut self) -> bool {
        self.tokens_chirho.peek().is_none()
    }

    /// Passes over the symbol, word or bracket if it is next.
    pub fn accept_chirho(&mut self, text_chirho: &str) -> bool {
        self.tokens_chirho
            .next_if(|token_chirho| match token_chirho {
                TokenChirho::WordChirho(word_chirho) | TokenChirho::SymbolChirho(word_chirho) => {
                    word_chirho == text_chirho
                }
                TokenChirho::BracketChirho(bracket_chirho) => {
                    text_chirho.starts_with(*bracket_chirho)
                }
                _ => false,
            })
            .is_some()
    }

    fn expect_chirho(&mut self, text_chirho: &str) {
        assert!(
            self.accept_chirho(text_chirho),
            "{text_chirho} was expected before {:?}",
            self.tokens_chirho.peek()
        );
    }

    pub fn word_chirho(&mut self) -> String {
        match self.tokens_chirho.next() {
            Some(TokenChirho::WordChirho(word_chirho)) => word_chirho,
            other_chirho => panic!("a name was expected, not {other_chirho:?}"),
        }
    }

    pub fn term_chirho(&mut self) -> TermChirho {
        if self.accept_chirho("forall") {
            let mut binders_chirho = Vec::new();
            let is_required_chirho = loop {
                if self.accept_chirho("->") {
                    break true;
                }
                if self.accept_chirho(".") {
                    break false;
                }
                binders_chirho.push(self.atom_chirho().expect("a variable"));
            };
            return TermChirho::QuantifiedChirho(
                is_required_chirho,
                binders_chirho,
                Box::new(self.term_chirho()),
            );
        }
        if self.accept_chirho("?") {
            let name_chirho = self.word_chirho();
            self.expect_chirho("::");
            return TermChirho::ParameterChirho(name_chirho, Box::new(self.term_chirho()));
        }
        let left_chirho = self.operators_chirho(0);
        if self.accept_chirho("=>") {
            let context_chirho = match left_chirho {
                TermChirho::TupleChirho(parts_chirho) => parts_chirho,
                one_chirho => vec![one_chirho],
            };
            TermChirho::ContextChirho(context_chirho, Box::new(self.term_chirho()))
        } else if self.accept_chirho("->") {
            TermChirho::FunctionChirho(None, Box::new(left_chirho), Box::new(self.term_chirho()))
        } else if self.accept_chirho("%") {
            let mult_chirho = self.atom_chirho().expect("a multiplicity");
            self.expect_chirho("->");
            TermChirho::FunctionChirho(
                Some(Box::new(mult_chirho)),
                Box::new(left_chirho),
                Box::new(self.term_chirho()),
            )
        } else {
            left_chirho
        }
    }

    /// Operators that bind at least so tightly, all to the left.
    fn operators_chirho(&mut self, least_chirho: u8) -> TermChirho {
        let mut left_chirho = self.application_chirho();
        while let Some(TokenChirho::SymbolChirho(operator_chirho)) =
            self.tokens_chirho.peek().cloned()
        {
            let level_chirho = match operator_chirho.as_str() {
                "~" | "~~" | "<=" => 4,
                "+" | "-" => 6,
                "*" => 7,
                "^" => 8,
                _ => break,
            };
            if level_chirho < least_chirho {
                break;
            }
            self.tokens_chirho.next();
            let right_chirho = self.operators_chirho(level_chirho + 1);
            left_chirho = TermChirho::ApplyChirho(
                Box::new(TermChirho::ApplyChirho(
                    Box::new(TermChirho::NameChirho(operator_chirho)),
                    Box::new(left_chirho),
                )),
                Box::new(right_chirho),
            );
        }
        left_chirho
    }

    fn application_chirho(&mut self) -> TermChirho {
        let mut function_chirho = self.atom_chirho().expect("a type");
        while let Some(argument_chirho) = self.atom_chirho() {
            function_chirho =
                TermChirho::ApplyChirho(Box::new(function_chirho), Box::new(argument_chirho));
        }
        function_chirho
    }

    pub fn atom_chirho(&mut self) -> Option<TermChirho> {
        let next_chirho = self
            .tokens_chirho
            .next_if(|token_chirho| match token_chirho {
                TokenChirho::SymbolChirho(_) => false,
                TokenChirho::BracketChirho(bracket_chirho) => matches!(bracket_chirho, '(' | '['),
                TokenChirho::WordChirho(word_chirho) => word_chirho != "where",
                _ => true,
            })?;
        Some(match next_chirho {
            TokenChirho::WordChirho(word_chirho) => TermChirho::NameChirho(word_chirho),
            TokenChirho::TickChirho(word_chirho) => TermChirho::PromotedChirho(word_chirho),
            TokenChirho::NumberChirho(number_chirho) => TermChirho::NumberChirho(number_chirho),
            TokenChirho::TextChirho(text_chirho) => TermChirho::TextChirho(text_chirho),
            TokenChirho::CharacterChirho(character_chirho) => {
                TermChirho::CharacterChirho(character_chirho)
            }
            TokenChirho::SymbolChirho(_) => unreachable!("symbols are left where they are"),
            TokenChirho::BracketChirho('[') => {
                if self.accept_chirho("]") {
                    return Some(TermChirho::NameChirho("List".to_owned()));
                }
                let element_chirho = self.term_chirho();
                self.expect_chirho("]");
                TermChirho::ListChirho(Box::new(element_chirho))
            }
            TokenChirho::BracketChirho(_) => {
                let mut parts_chirho = Vec::new();
                if self.accept_chirho(")") {
                    return Some(TermChirho::TupleChirho(parts_chirho));
                }
                loop {
                    parts_chirho.push(self.term_chirho());
                    if self.accept_chirho("::") {
                        let kind_chirho = self.term_chirho();
                        let term_chirho = parts_chirho.pop().expect("a type before its kind");
                        parts_chirho.push(TermChirho::SignatureChirho(
                            Box::new(term_chirho),
                            Box::new(kind_chirho),
                        ));
                    }
                    if !self.accept_chirho(",") {
                        break;
                    }
                }
                self.expect_chirho(")");
                if parts_chirho.len() == 1 {
                    parts_chirho.swap_remove(0)
                } else {
                    TermChirho::TupleChirho(parts_chirho)
                }
            }
        })
    }
}
