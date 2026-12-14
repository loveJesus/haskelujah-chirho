// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! The declaration grammar of utils/genprimopcode/Parser.y.source. Only a
//! pinned build input is accepted. Fail the build on an unconsumed token,
//! changed default schema or unknown type language.

use crate::families_chirho::{VectorSpecChirho, access_ops_chirho};
use std::collections::BTreeMap;

#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct ExprChirho {
    pub head_chirho: String,
    pub args_chirho: Vec<Self>,
}

impl ExprChirho {
    pub fn new_chirho(head_chirho: impl Into<String>, args_chirho: Vec<Self>) -> Self {
        Self {
            head_chirho: head_chirho.into(),
            args_chirho,
        }
    }

    pub fn atom_chirho(name_chirho: impl Into<String>) -> Self {
        Self::new_chirho(name_chirho, Vec::new())
    }

    pub fn variable_chirho(&self) -> bool {
        self.head_chirho
            .starts_with(|c_chirho: char| c_chirho.is_ascii_lowercase())
    }
}

pub type OptionsChirho = BTreeMap<String, String>;

#[derive(Clone, Debug)]
pub struct DeclarationChirho {
    pub name_chirho: String,
    pub constructor_chirho: String,
    pub comparison_chirho: bool,
    pub ty_chirho: ExprChirho,
    pub options_chirho: OptionsChirho,
    pub vector_chirho: Option<VectorSpecChirho>,
}

#[derive(Default)]
pub struct CatalogueChirho {
    pub operations_chirho: Vec<DeclarationChirho>,
    pub pseudo_chirho: Vec<DeclarationChirho>,
    pub types_chirho: Vec<DeclarationChirho>,
}

const KEYS_CHIRHO: &[&str] = &[
    "can_fail_warning",
    "cheap",
    "code_size",
    "commutable",
    "defined_bits",
    "deprecated_msg",
    "div_like",
    "effect",
    "fixity",
    "out_of_line",
    "strictness",
    "work_free",
];

/// Keep a balanced braced string intact, including inner comments, braces
/// and non-ASCII prose. Top-level comments are different lexer tokens.
fn braced_end_chirho(source_chirho: &str) -> usize {
    let mut depth_chirho = 0;
    for (at_chirho, byte_chirho) in source_chirho.bytes().enumerate() {
        match byte_chirho {
            b'{' => depth_chirho += 1,
            b'}' if depth_chirho == 1 => return at_chirho + 1,
            b'}' => depth_chirho -= 1,
            _ => (),
        }
    }
    panic!("unterminated braced text in primops.txt.pp")
}

fn lex_chirho(mut source_chirho: &str) -> Vec<&str> {
    let mut tokens_chirho = Vec::new();
    while !source_chirho.is_empty() {
        source_chirho = source_chirho.trim_start();
        if source_chirho.is_empty() {
            break;
        }
        if source_chirho.starts_with("--") || source_chirho.starts_with("# ") {
            // A line comment or a line marker from the preprocessor.
            source_chirho = source_chirho
                .split_once('\n')
                .map_or("", |(_, tail_chirho)| tail_chirho);
            continue;
        }
        let size_chirho = match source_chirho.as_bytes()[0] {
            b'{' => braced_end_chirho(source_chirho),
            b'"' => {
                2 + source_chirho[1..]
                    .find('"')
                    .expect("unterminated quoted occurrence")
            }
            _ if ["->", "=>", "(#", "#)"]
                .iter()
                .any(|&pair_chirho| source_chirho.starts_with(pair_chirho)) =>
            {
                2
            }
            b'=' | b',' | b'(' | b')' | b'[' | b']' | b'<' | b'>' => 1,
            _ => {
                let count_chirho = source_chirho
                    .bytes()
                    .take_while(|byte_chirho| {
                        byte_chirho.is_ascii_alphanumeric() || matches!(byte_chirho, b'#' | b'_')
                    })
                    .count();
                assert_ne!(
                    count_chirho,
                    0,
                    "unexpected token in primops.txt.pp: {:?}",
                    source_chirho.lines().next()
                );
                count_chirho
            }
        };
        let (token_chirho, rest_chirho) = source_chirho.split_at(size_chirho);
        tokens_chirho.push(token_chirho);
        source_chirho = rest_chirho;
    }
    tokens_chirho
}

struct ParserChirho<'src_chirho> {
    tokens_chirho: &'src_chirho [&'src_chirho str],
}

impl<'src_chirho> ParserChirho<'src_chirho> {
    fn peek_chirho(&self) -> &'src_chirho str {
        self.tokens_chirho.first().copied().unwrap_or("")
    }

    fn take_chirho(&mut self) -> &'src_chirho str {
        let (first_chirho, rest_chirho) = self
            .tokens_chirho
            .split_first()
            .expect("unexpected end of primops.txt.pp");
        self.tokens_chirho = rest_chirho;
        first_chirho
    }

    fn accept_chirho(&mut self, token_chirho: &str) -> bool {
        if self.peek_chirho() != token_chirho {
            return false;
        }
        self.take_chirho();
        true
    }

    fn expect_chirho(&mut self, token_chirho: &str) {
        assert_eq!(
            self.take_chirho(),
            token_chirho,
            "expected a different primop token"
        );
    }

    fn description_chirho(&mut self) -> Option<&'src_chirho str> {
        let text_chirho = self.peek_chirho().strip_prefix('{')?.strip_suffix('}')?;
        self.take_chirho();
        Some(text_chirho)
    }

    fn quoted_chirho(&mut self) -> String {
        self.take_chirho()
            .strip_prefix('"')
            .and_then(|name_chirho| name_chirho.strip_suffix('"'))
            .expect("quoted name")
            .to_owned()
    }

    fn vectors_chirho(&mut self) -> Vec<VectorSpecChirho> {
        self.expect_chirho("[");
        let mut items_chirho = Vec::new();
        while self.accept_chirho("<") {
            let element_chirho = self.take_chirho().to_owned();
            self.expect_chirho(",");
            let scalar_chirho = self.take_chirho().to_owned();
            self.expect_chirho(",");
            let lanes_chirho = self.take_chirho().parse().expect("lane count");
            self.expect_chirho(">");
            items_chirho.push(VectorSpecChirho {
                element_chirho,
                scalar_chirho,
                lanes_chirho,
            });
            if !self.accept_chirho(",") {
                break;
            }
        }
        self.expect_chirho("]");
        items_chirho
    }

    fn options_chirho(&mut self) -> (OptionsChirho, Option<Vec<VectorSpecChirho>>) {
        let mut options_chirho = OptionsChirho::new();
        let mut vectors_chirho = None;
        while self.tokens_chirho.get(1) == Some(&"=") {
            let key_chirho = self.take_chirho();
            self.expect_chirho("=");
            if key_chirho == "vector" {
                assert!(
                    vectors_chirho.replace(self.vectors_chirho()).is_none(),
                    "duplicate vector option"
                );
                continue;
            }
            assert!(
                KEYS_CHIRHO.contains(&key_chirho),
                "unknown attribute {key_chirho}"
            );
            let value_chirho = if let Some(text_chirho) = self.description_chirho() {
                text_chirho.trim().to_owned()
            } else {
                let first_chirho = self.take_chirho();
                if key_chirho == "fixity" && first_chirho != "Nothing" {
                    format!("{first_chirho} {}", self.take_chirho())
                } else {
                    first_chirho.to_owned()
                }
            };
            assert!(
                options_chirho
                    .insert(key_chirho.to_owned(), value_chirho)
                    .is_none(),
                "duplicate {key_chirho}"
            );
        }
        (options_chirho, vectors_chirho)
    }

    fn simple_chirho(&mut self) -> Option<ExprChirho> {
        let next_chirho = self.peek_chirho();
        if matches!(
            next_chirho,
            "primop"
                | "primtype"
                | "pseudoop"
                | "section"
                | "with"
                | "bytearray_access_ops"
                | "addr_access_ops"
                | "thats_all_folks"
        ) {
            return None;
        }
        if self.tokens_chirho.starts_with(&["(", ")"]) {
            self.tokens_chirho = &self.tokens_chirho[2..];
            return Some(ExprChirho::atom_chirho("()"));
        }
        if self.tokens_chirho.starts_with(&["(", "->", ")"]) {
            self.tokens_chirho = &self.tokens_chirho[3..];
            return Some(ExprChirho::atom_chirho("->"));
        }
        next_chirho
            .starts_with(|c_chirho: char| c_chirho.is_ascii_alphabetic())
            .then(|| ExprChirho::atom_chirho(self.take_chirho()))
    }

    fn atom_chirho(&mut self) -> ExprChirho {
        if let Some(mut expr_chirho) = self.simple_chirho() {
            if !expr_chirho.variable_chirho() {
                while let Some(arg_chirho) = self.simple_chirho() {
                    expr_chirho.args_chirho.push(arg_chirho);
                }
            }
            return expr_chirho;
        }
        if self.accept_chirho("(#") {
            let mut elements_chirho = Vec::new();
            if !self.accept_chirho("#)") {
                loop {
                    elements_chirho.push(self.ty_chirho());
                    if !self.accept_chirho(",") {
                        break;
                    }
                }
                self.expect_chirho("#)");
            }
            return ExprChirho::new_chirho("(# #)", elements_chirho);
        }
        self.expect_chirho("(");
        let ty_chirho = self.ty_chirho();
        self.expect_chirho(")");
        ty_chirho
    }

    fn ty_chirho(&mut self) -> ExprChirho {
        let left_chirho = self.atom_chirho();
        let arrow_chirho = self.peek_chirho();
        if matches!(arrow_chirho, "->" | "=>") {
            self.take_chirho();
            ExprChirho::new_chirho(arrow_chirho, vec![left_chirho, self.ty_chirho()])
        } else {
            left_chirho
        }
    }

    fn declaration_chirho(
        &mut self,
        entry_chirho: &str,
        defaults_chirho: &OptionsChirho,
        catalogue_chirho: &mut CatalogueChirho,
    ) {
        let constructor_chirho = if entry_chirho == "primop" {
            self.take_chirho().to_owned()
        } else {
            String::new()
        };
        let mut name_chirho = if entry_chirho == "primtype" {
            String::new()
        } else {
            self.quoted_chirho()
        };
        let comparison_chirho = entry_chirho == "primop" && self.accept_chirho("Compare");
        if entry_chirho == "primop" && !comparison_chirho {
            self.expect_chirho("GenPrimOp");
        }
        let ty_chirho = self.ty_chirho();
        if entry_chirho == "primtype" {
            name_chirho.clone_from(&ty_chirho.head_chirho);
        }
        self.description_chirho();
        let mut options_chirho = defaults_chirho.clone();
        let mut vectors_chirho = None;
        if self.accept_chirho("with") {
            let (overrides_chirho, template_chirho) = self.options_chirho();
            options_chirho.extend(overrides_chirho);
            vectors_chirho = template_chirho;
        }
        let destination_chirho = match entry_chirho {
            "primop" => &mut catalogue_chirho.operations_chirho,
            "primtype" => &mut catalogue_chirho.types_chirho,
            "pseudoop" => &mut catalogue_chirho.pseudo_chirho,
            _ => unreachable!(),
        };
        let declaration_chirho = DeclarationChirho {
            name_chirho,
            constructor_chirho,
            comparison_chirho,
            ty_chirho,
            options_chirho,
            vector_chirho: None,
        };
        if let Some(list_chirho) = vectors_chirho {
            assert_ne!(entry_chirho, "pseudoop");
            assert!(!list_chirho.is_empty());
            destination_chirho.extend(
                list_chirho
                    .into_iter()
                    .map(|vector_chirho| vector_chirho.expand_chirho(&declaration_chirho)),
            );
        } else {
            destination_chirho.push(declaration_chirho);
        }
    }
}

pub fn parse_chirho(text_chirho: &str) -> CatalogueChirho {
    let tokens_chirho = lex_chirho(text_chirho);
    let mut parser_chirho = ParserChirho {
        tokens_chirho: &tokens_chirho,
    };
    parser_chirho.expect_chirho("defaults");
    let (defaults_chirho, vectors_chirho) = parser_chirho.options_chirho();
    assert!(
        defaults_chirho
            .keys()
            .map(String::as_str)
            .eq(KEYS_CHIRHO.iter().copied())
    );
    assert_eq!(vectors_chirho, Some(Vec::new()));
    let mut catalogue_chirho = CatalogueChirho::default();
    loop {
        match parser_chirho.take_chirho() {
            "section" => {
                parser_chirho.quoted_chirho();
                parser_chirho.description_chirho();
            }
            "thats_all_folks" => break,
            entry_chirho @ ("bytearray_access_ops" | "addr_access_ops") => {
                catalogue_chirho.operations_chirho.extend(access_ops_chirho(
                    entry_chirho == "addr_access_ops",
                    &defaults_chirho,
                ))
            }
            entry_chirho @ ("primtype" | "primop" | "pseudoop") => parser_chirho
                .declaration_chirho(entry_chirho, &defaults_chirho, &mut catalogue_chirho),
            unexpected_chirho => panic!("unexpected primitive entry: {unexpected_chirho}"),
        }
    }
    assert!(
        parser_chirho.tokens_chirho.is_empty(),
        "unread primitive input"
    );
    catalogue_chirho
}
