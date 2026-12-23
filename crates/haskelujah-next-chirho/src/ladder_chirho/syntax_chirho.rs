// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! The rows of one source: its declarations, the bytes each covers, and what the reader
//! refuses inside those bytes.
//!
//! A declaration here is what the layout rule tells apart, not what the parser does: it
//! runs from one token at the column of the module's body to the next one, and a header
//! runs from `module` to its `where`. The parser can leave a declaration it gave up on in
//! pieces, some of them whole-looking, and a piece is not a declaration. A declaration is
//! `parsed` when the parser built all of it with no recovery, joined it with no neighbour,
//! and the syntax tree kept it.
//!
//! A refusal that stands between declarations, as a pragma of its own does, is a row of its
//! own. One that is about the source as a whole leaves no row of that source read.
//! workflow: next-pipeline-chirho/library-ladder-chirho

use haskelujah_ast_chirho::decl_chirho::DeclChirho;
use haskelujah_ast_chirho::module_chirho::ModuleChirho;
use haskelujah_ast_chirho::pat_chirho::PatChirho;
use haskelujah_syntax_chirho::green_chirho::{GreenElementChirho, GreenNodeChirho};
use haskelujah_syntax_chirho::token_chirho::TokenKindChirho;

use super::{LevelChirho, RowChirho, RowKindChirho};
use crate::next_chirho::parse_chirho::{ParseFaultChirho, ParseReportChirho};

/// The name of the row that stands for a source nothing of which could be told apart.
pub(super) const WHOLE_SOURCE_CHIRHO: &str = "(source)";

/// The parser put tokens of two declarations into one node.
const JOINED_CHIRHO: &str = "the parser read this declaration and a neighbour as one";

/// The parser put a token of the declaration into no node.
const OUTSIDE_CHIRHO: &str = "the parser left a part of this declaration outside every declaration";

/// The parser built the declaration and the syntax tree has no declaration for it.
const DROPPED_CHIRHO: &str = "the syntax tree keeps nothing of this declaration";

/// The most characters a row's name takes from the source.
const HEAD_CHARACTERS_CHIRHO: usize = 96;

/// A row with the bytes of the source it answers for: one stretch for each declaration it
/// is made of, as a signature and the clauses it is for are several.
pub(super) struct PlacedChirho {
    pub row_chirho: RowChirho,
    pub ranges_chirho: Vec<(usize, usize)>,
}

impl PlacedChirho {
    /// Whether a byte of the source is one this row answers for.
    pub(super) fn holds_chirho(&self, byte_chirho: usize) -> bool {
        self.meets_chirho(byte_chirho, byte_chirho + 1)
    }

    fn meets_chirho(&self, from_chirho: usize, to_chirho: usize) -> bool {
        self.ranges_chirho.iter().any(|(start_chirho, end_chirho)| {
            from_chirho < *end_chirho && *start_chirho < to_chirho
        })
    }
}

/// A refusal as the ladder names it: the reader's message, and what stood there.
pub(super) fn refusal_chirho(fault_chirho: &ParseFaultChirho) -> String {
    match &fault_chirho.detail_chirho {
        Some(detail_chirho) => format!("{} [{detail_chirho}]", fault_chirho.message_chirho),
        None => fault_chirho.message_chirho.clone(),
    }
}

fn add_chirho(list_chirho: &mut Vec<String>, refusal_chirho: &str) {
    if !list_chirho
        .iter()
        .any(|known_chirho| known_chirho == refusal_chirho)
    {
        list_chirho.push(refusal_chirho.to_owned());
    }
}

/// One token of the source that has text.
struct LexemeChirho<'a> {
    start_chirho: usize,
    kind_chirho: TokenKindChirho,
    text_chirho: &'a str,
    /// The node at the top level it stands in. The blanks and comments between
    /// declarations stand in none.
    node_chirho: Option<usize>,
}

impl LexemeChirho<'_> {
    fn end_chirho(&self) -> usize {
        self.start_chirho + self.text_chirho.len()
    }

    /// Neither a blank, nor a comment, nor a pragma, nor a line marker.
    fn written_chirho(&self) -> bool {
        !matches!(
            self.kind_chirho,
            TokenKindChirho::WhitespaceTriviaChirho
                | TokenKindChirho::LineCommentTriviaChirho
                | TokenKindChirho::BlockCommentTriviaChirho
                | TokenKindChirho::DocCommentTriviaChirho
                | TokenKindChirho::PragmaChirho
                | TokenKindChirho::LineMarkerTriviaChirho
        )
    }
}

/// One declaration as the layout rule tells it apart.
struct ItemChirho {
    /// Its first and its last written token.
    first_chirho: usize,
    last_chirho: usize,
    start_chirho: usize,
    /// Past its last written token, and past a pragma that follows it without starting a line
    /// at the body's column.
    end_chirho: usize,
}

fn lexemes_chirho<'a>(
    node_chirho: &'a GreenNodeChirho,
    owner_chirho: Option<usize>,
    at_chirho: &mut usize,
    found_chirho: &mut Vec<LexemeChirho<'a>>,
) {
    for child_chirho in node_chirho.children_chirho() {
        match child_chirho {
            GreenElementChirho::NodeChirho(child_chirho) => {
                lexemes_chirho(child_chirho, owner_chirho, at_chirho, found_chirho);
            }
            GreenElementChirho::TokenChirho(token_chirho) => {
                let text_chirho = token_chirho.text_chirho();
                if !text_chirho.is_empty() {
                    found_chirho.push(LexemeChirho {
                        start_chirho: *at_chirho,
                        kind_chirho: token_chirho.kind_chirho(),
                        text_chirho,
                        node_chirho: owner_chirho,
                    });
                }
                *at_chirho += text_chirho.len();
            }
        }
    }
}

/// The tokens of a tree in source order, and for each node at its top level the bytes its
/// written tokens cover.
fn read_tree_chirho(
    root_chirho: &GreenNodeChirho,
) -> (Vec<LexemeChirho<'_>>, Vec<Option<(usize, usize)>>) {
    let mut lexemes_chirho = Vec::new();
    let mut nodes_chirho = Vec::new();
    let mut at_chirho = 0_usize;
    for child_chirho in root_chirho.children_chirho() {
        match child_chirho {
            GreenElementChirho::NodeChirho(node_chirho) => {
                let from_chirho = lexemes_chirho.len();
                self::lexemes_chirho(
                    node_chirho,
                    Some(nodes_chirho.len()),
                    &mut at_chirho,
                    &mut lexemes_chirho,
                );
                let mut written_chirho = lexemes_chirho[from_chirho..]
                    .iter()
                    .filter(|lexeme_chirho| lexeme_chirho.written_chirho());
                let first_chirho = written_chirho.next();
                let last_chirho = written_chirho.next_back().or(first_chirho);
                nodes_chirho.push(first_chirho.zip(last_chirho).map(
                    |(first_chirho, last_chirho)| {
                        (first_chirho.start_chirho, last_chirho.end_chirho())
                    },
                ));
            }
            GreenElementChirho::TokenChirho(token_chirho) => {
                let text_chirho = token_chirho.text_chirho();
                if !text_chirho.is_empty() {
                    lexemes_chirho.push(LexemeChirho {
                        start_chirho: at_chirho,
                        kind_chirho: token_chirho.kind_chirho(),
                        text_chirho,
                        node_chirho: None,
                    });
                }
                at_chirho += text_chirho.len();
            }
        }
    }
    (lexemes_chirho, nodes_chirho)
}

/// The column a byte of the source stands in: the first is 1, and tab stops are eight apart.
fn column_chirho(text_chirho: &str, byte_chirho: usize) -> usize {
    let line_chirho = text_chirho[..byte_chirho]
        .rfind('\n')
        .map_or(0, |newline_chirho| newline_chirho + 1);
    text_chirho[line_chirho..byte_chirho]
        .chars()
        .fold(1, |column_chirho, character_chirho| {
            if character_chirho == '\t' {
                (column_chirho - 1) / 8 * 8 + 9
            } else {
                column_chirho + 1
            }
        })
}

/// The declarations of a source by the layout rule. A token that is the first of its line,
/// at the column of the body or left of it and inside no braces, begins one. The header
/// is one from `module` to its `where`, and the token after that `where` sets the column of
/// the body. A source with no header has the column of its first token.
// workflow: next-pipeline-chirho/library-ladder-chirho (declarations by layout)
fn items_chirho(text_chirho: &str, lexemes_chirho: &[LexemeChirho<'_>]) -> Vec<ItemChirho> {
    let mut items_chirho: Vec<ItemChirho> = Vec::new();
    let mut body_column_chirho: Option<usize> = None;
    let mut header_seen_chirho = false;
    let mut in_header_chirho = false;
    let mut body_next_chirho = false;
    let mut braces_chirho = 0_usize;
    // Where the token or pragma before ended.
    let mut before_chirho: Option<usize> = None;
    for (index_chirho, lexeme_chirho) in lexemes_chirho.iter().enumerate() {
        let pragma_chirho = lexeme_chirho.kind_chirho == TokenKindChirho::PragmaChirho;
        if !pragma_chirho && !lexeme_chirho.written_chirho() {
            continue;
        }
        let end_chirho = lexeme_chirho.end_chirho();
        let starts_line_chirho = before_chirho.is_none_or(|before_chirho| {
            text_chirho[before_chirho..lexeme_chirho.start_chirho].contains('\n')
        });
        before_chirho = Some(end_chirho);
        let at_margin_chirho = !in_header_chirho
            && braces_chirho == 0
            && starts_line_chirho
            && body_column_chirho.is_none_or(|body_chirho| {
                column_chirho(text_chirho, lexeme_chirho.start_chirho) <= body_chirho
            });
        if pragma_chirho {
            // At the margin it stands between declarations. Anywhere else it is part of the
            // declaration it follows.
            if !at_margin_chirho
                && !body_next_chirho
                && let Some(item_chirho) = items_chirho.last_mut()
            {
                item_chirho.end_chirho = end_chirho;
            }
            continue;
        }
        if at_margin_chirho || body_next_chirho || items_chirho.is_empty() {
            items_chirho.push(ItemChirho {
                first_chirho: index_chirho,
                last_chirho: index_chirho,
                start_chirho: lexeme_chirho.start_chirho,
                end_chirho,
            });
            if lexeme_chirho.kind_chirho == TokenKindChirho::ModuleKeywordChirho
                && !header_seen_chirho
            {
                header_seen_chirho = true;
                in_header_chirho = true;
            } else if body_next_chirho || body_column_chirho.is_none() {
                body_column_chirho = Some(column_chirho(text_chirho, lexeme_chirho.start_chirho));
            }
            body_next_chirho = false;
        } else if let Some(item_chirho) = items_chirho.last_mut() {
            item_chirho.last_chirho = index_chirho;
            item_chirho.end_chirho = end_chirho;
        }
        if in_header_chirho && lexeme_chirho.kind_chirho == TokenKindChirho::WhereKeywordChirho {
            in_header_chirho = false;
            body_next_chirho = true;
        }
        match lexeme_chirho.kind_chirho {
            TokenKindChirho::LeftBraceChirho => braces_chirho += 1,
            TokenKindChirho::RightBraceChirho => braces_chirho = braces_chirho.saturating_sub(1),
            _ => {}
        }
    }
    items_chirho
}

/// What a declaration is, by the words it begins with: Haskell's declarations other than
/// those of values begin with a word of their own. The parser is not asked, so that a
/// declaration it misreads is still counted as what it is.
fn written_kind_chirho(
    first_chirho: &LexemeChirho<'_>,
    second_chirho: Option<&LexemeChirho<'_>>,
) -> RowKindChirho {
    let second_is_chirho = |kind_chirho: TokenKindChirho| {
        second_chirho.is_some_and(|second_chirho| second_chirho.kind_chirho == kind_chirho)
    };
    match first_chirho.kind_chirho {
        TokenKindChirho::ModuleKeywordChirho => RowKindChirho::HeaderChirho,
        TokenKindChirho::ImportKeywordChirho => RowKindChirho::ImportChirho,
        TokenKindChirho::DataKeywordChirho
        | TokenKindChirho::NewtypeKeywordChirho
        | TokenKindChirho::TypeKeywordChirho => {
            if second_is_chirho(TokenKindChirho::InstanceKeywordChirho) {
                RowKindChirho::InstanceChirho
            } else {
                RowKindChirho::TypeChirho
            }
        }
        TokenKindChirho::ClassKeywordChirho => RowKindChirho::ClassChirho,
        TokenKindChirho::InstanceKeywordChirho | TokenKindChirho::DerivingKeywordChirho => {
            RowKindChirho::InstanceChirho
        }
        TokenKindChirho::InfixKeywordChirho
        | TokenKindChirho::InfixlKeywordChirho
        | TokenKindChirho::InfixrKeywordChirho => RowKindChirho::FixityChirho,
        TokenKindChirho::ForeignKeywordChirho => RowKindChirho::ForeignChirho,
        TokenKindChirho::DefaultKeywordChirho => RowKindChirho::OtherChirho,
        TokenKindChirho::VarIdChirho
            if first_chirho.text_chirho == "pattern"
                && second_is_chirho(TokenKindChirho::ConIdChirho) =>
        {
            RowKindChirho::PatternChirho
        }
        // What the C preprocessor writes at the start of a line to name a file and a line.
        TokenKindChirho::VarSymChirho
            if first_chirho.text_chirho == "#"
                && second_is_chirho(TokenKindChirho::IntegerLiteralChirho) =>
        {
            RowKindChirho::TextChirho
        }
        _ => RowKindChirho::ValueChirho,
    }
}

/// The tokens at which the head of a declaration ends, by what the declaration is.
fn head_ends_chirho(kind_chirho: RowKindChirho) -> &'static [TokenKindChirho] {
    match kind_chirho {
        RowKindChirho::HeaderChirho | RowKindChirho::ImportChirho => &[
            TokenKindChirho::LeftParenChirho,
            TokenKindChirho::WhereKeywordChirho,
            TokenKindChirho::HidingKeywordChirho,
        ],
        RowKindChirho::TypeChirho | RowKindChirho::ClassChirho | RowKindChirho::InstanceChirho => {
            &[
                TokenKindChirho::WhereKeywordChirho,
                TokenKindChirho::EqualsChirho,
                TokenKindChirho::DoubleColonChirho,
            ]
        }
        RowKindChirho::ValueChirho
        | RowKindChirho::ForeignChirho
        | RowKindChirho::PatternChirho => &[
            TokenKindChirho::EqualsChirho,
            TokenKindChirho::DoubleColonChirho,
            TokenKindChirho::PipeChirho,
            TokenKindChirho::LeftArrowChirho,
        ],
        _ => &[],
    }
}

/// The head of a declaration as it is written, comments left out and every run of blanks
/// made one blank.
fn head_chirho(lexemes_chirho: &[LexemeChirho<'_>], ends_chirho: &[TokenKindChirho]) -> String {
    let mut head_chirho = String::new();
    let mut gap_chirho = false;
    for lexeme_chirho in lexemes_chirho {
        if !lexeme_chirho.written_chirho() {
            gap_chirho = true;
            continue;
        }
        if ends_chirho.contains(&lexeme_chirho.kind_chirho)
            || head_chirho.chars().count() >= HEAD_CHARACTERS_CHIRHO
        {
            break;
        }
        if gap_chirho && !head_chirho.is_empty() {
            head_chirho.push(' ');
        }
        gap_chirho = false;
        head_chirho.push_str(lexeme_chirho.text_chirho);
    }
    shown_chirho(&head_chirho)
}

/// A stretch of source as a name: on one line, its blanks made single, cut to length.
fn shown_chirho(text_chirho: &str) -> String {
    text_chirho
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .take(HEAD_CHARACTERS_CHIRHO)
        .collect()
}

/// The names a declaration of values binds as far as its first tokens say: `f` of `f x = …`
/// and of `f :: …`, each name of `f, g :: …`, and `+` of `(+) …`. Nothing for a definition
/// written with its operator between its arguments.
fn written_binders_chirho(written_chirho: &[&LexemeChirho<'_>]) -> Vec<String> {
    let kind_chirho = |index_chirho: usize| {
        written_chirho
            .get(index_chirho)
            .map(|lexeme_chirho| lexeme_chirho.kind_chirho)
    };
    let symbol_chirho = |index_chirho: usize| {
        matches!(
            kind_chirho(index_chirho),
            Some(TokenKindChirho::VarSymChirho | TokenKindChirho::ConSymChirho)
        )
    };
    if kind_chirho(0) == Some(TokenKindChirho::LeftParenChirho)
        && symbol_chirho(1)
        && kind_chirho(2) == Some(TokenKindChirho::RightParenChirho)
    {
        return vec![written_chirho[1].text_chirho.to_owned()];
    }
    if kind_chirho(0) != Some(TokenKindChirho::VarIdChirho) {
        return Vec::new();
    }
    let mut names_chirho = vec![written_chirho[0].text_chirho.to_owned()];
    let mut next_chirho = 1;
    while kind_chirho(next_chirho) == Some(TokenKindChirho::CommaChirho)
        && kind_chirho(next_chirho + 1) == Some(TokenKindChirho::VarIdChirho)
    {
        names_chirho.push(written_chirho[next_chirho + 1].text_chirho.to_owned());
        next_chirho += 2;
    }
    let signature_chirho = kind_chirho(next_chirho) == Some(TokenKindChirho::DoubleColonChirho);
    let infix_chirho = symbol_chirho(1) || kind_chirho(1) == Some(TokenKindChirho::BacktickChirho);
    if signature_chirho || (names_chirho.len() == 1 && !infix_chirho) {
        names_chirho
    } else {
        Vec::new()
    }
}

/// What the syntax tree keeps of the top level: the byte each of its declarations and
/// imports starts at, in order, and the values bound there by name.
#[derive(Default)]
pub(super) struct KeptChirho {
    pub starts_chirho: Vec<usize>,
    pub binders_chirho: Vec<(usize, String)>,
}

/// Each clause of a function is kept, since each is a declaration of its own in the source.
fn kept_chirho(module_chirho: &ModuleChirho) -> KeptChirho {
    let mut kept_chirho = KeptChirho {
        starts_chirho: module_chirho
            .imports_chirho
            .iter()
            .map(|import_chirho| import_chirho.span_chirho.start_chirho().as_usize_chirho())
            .collect(),
        binders_chirho: Vec::new(),
    };
    for declaration_chirho in &module_chirho.decls_chirho {
        let start_chirho = declaration_chirho
            .span_chirho()
            .start_chirho()
            .as_usize_chirho();
        kept_chirho.starts_chirho.push(start_chirho);
        match declaration_chirho {
            DeclChirho::TypeSigChirho { name_chirho, .. }
            | DeclChirho::PatBindChirho {
                pat_chirho: PatChirho::VarChirho(name_chirho),
                ..
            } => kept_chirho
                .binders_chirho
                .push((start_chirho, name_chirho.text_chirho().to_owned())),
            DeclChirho::FunBindChirho {
                name_chirho,
                matches_chirho,
                ..
            } => {
                kept_chirho
                    .binders_chirho
                    .push((start_chirho, name_chirho.text_chirho().to_owned()));
                for clause_chirho in matches_chirho {
                    let start_chirho = clause_chirho.span_chirho.start_chirho().as_usize_chirho();
                    kept_chirho.starts_chirho.push(start_chirho);
                    kept_chirho
                        .binders_chirho
                        .push((start_chirho, name_chirho.text_chirho().to_owned()));
                }
            }
            _ => {}
        }
    }
    kept_chirho.starts_chirho.sort_unstable();
    kept_chirho
}

/// The source a row is of.
#[derive(Clone, Copy)]
pub(super) struct SourceTextChirho<'a> {
    pub package_chirho: &'static str,
    pub module_chirho: &'a str,
    pub text_chirho: &'a str,
}

impl SourceTextChirho<'_> {
    /// A row of this source over a stretch of its bytes, unread until it is shown read, and
    /// with no file and line until [`rows_chirho`] asks the source's line markers.
    fn row_chirho(
        &self,
        kind_chirho: RowKindChirho,
        declaration_chirho: String,
        (start_chirho, end_chirho): (usize, usize),
    ) -> PlacedChirho {
        PlacedChirho {
            row_chirho: RowChirho {
                package_chirho: self.package_chirho,
                module_chirho: self.module_chirho.to_owned(),
                kind_chirho,
                declaration_chirho,
                file_chirho: None,
                line_chirho: 0,
                level_chirho: LevelChirho::UnreadChirho,
                refusals_chirho: Vec::new(),
                waits_on_chirho: Vec::new(),
            },
            ranges_chirho: vec![(start_chirho, end_chirho)],
        }
    }

    fn whole_chirho(&self) -> PlacedChirho {
        self.row_chirho(
            RowKindChirho::SourceChirho,
            WHOLE_SOURCE_CHIRHO.into(),
            (0, self.text_chirho.len()),
        )
    }
}

/// The rows of one source as the reader left it, each `parsed` or `unread`, and each with
/// the file and line its first byte came from.
// workflow: next-pipeline-chirho/library-ladder-chirho (rows of a source),
// next-pipeline-chirho/sources-chirho/line-markers-chirho (where a row came from)
pub(super) fn rows_chirho(
    source_chirho: SourceTextChirho<'_>,
    report_chirho: &ParseReportChirho,
) -> Vec<PlacedChirho> {
    let mut rows_chirho = match &report_chirho.read_chirho {
        Some(read_chirho) => built_rows_chirho(
            source_chirho,
            &read_chirho.green_chirho,
            &kept_chirho(&read_chirho.lowered_chirho.module_chirho),
            &report_chirho.faults_chirho,
        ),
        None => {
            // The reading ended before there was a tree: nothing can be told apart.
            let mut whole_chirho = source_chirho.whole_chirho();
            for fault_chirho in &report_chirho.faults_chirho {
                add_chirho(
                    &mut whole_chirho.row_chirho.refusals_chirho,
                    &refusal_chirho(fault_chirho),
                );
            }
            vec![whole_chirho]
        }
    };
    for row_chirho in &mut rows_chirho {
        let (file_chirho, line_chirho) = report_chirho
            .lines_chirho
            .place_chirho(row_chirho.ranges_chirho[0].0);
        row_chirho.row_chirho.file_chirho = file_chirho.map(str::to_owned);
        row_chirho.row_chirho.line_chirho = line_chirho;
    }
    rows_chirho
}

/// The rows of a source from the tree the parser built for it, what the syntax tree keeps
/// of that, and what the reader refuses.
pub(super) fn built_rows_chirho(
    source_chirho: SourceTextChirho<'_>,
    green_chirho: &GreenNodeChirho,
    kept_chirho: &KeptChirho,
    faults_chirho: &[ParseFaultChirho],
) -> Vec<PlacedChirho> {
    let text_chirho = source_chirho.text_chirho;
    let (lexemes_chirho, nodes_chirho) = read_tree_chirho(green_chirho);
    let items_chirho = items_chirho(text_chirho, &lexemes_chirho);
    let mut rows_chirho: Vec<PlacedChirho> = Vec::new();
    for item_chirho in &items_chirho {
        let within_chirho = |byte_chirho: usize| {
            item_chirho.start_chirho <= byte_chirho && byte_chirho < item_chirho.end_chirho
        };
        let of_item_chirho = &lexemes_chirho[item_chirho.first_chirho..=item_chirho.last_chirho];
        let written_chirho: Vec<&LexemeChirho<'_>> = of_item_chirho
            .iter()
            .filter(|lexeme_chirho| lexeme_chirho.written_chirho())
            .collect();
        let mut refusals_chirho = Vec::new();
        for fault_chirho in faults_chirho {
            if let Some((from_chirho, to_chirho)) = fault_chirho.span_chirho
                && from_chirho < item_chirho.end_chirho
                && item_chirho.start_chirho < to_chirho.max(from_chirho + 1)
            {
                add_chirho(&mut refusals_chirho, &refusal_chirho(fault_chirho));
            }
        }
        for lexeme_chirho in &written_chirho {
            match lexeme_chirho.node_chirho {
                Some(node_chirho) => {
                    if nodes_chirho[node_chirho].is_some_and(|(start_chirho, end_chirho)| {
                        start_chirho < item_chirho.start_chirho
                            || end_chirho > item_chirho.end_chirho
                    }) {
                        add_chirho(&mut refusals_chirho, JOINED_CHIRHO);
                    }
                }
                None if lexeme_chirho.kind_chirho != TokenKindChirho::SemicolonChirho => {
                    add_chirho(&mut refusals_chirho, OUTSIDE_CHIRHO);
                }
                None => {}
            }
        }
        let kind_chirho = written_kind_chirho(written_chirho[0], written_chirho.get(1).copied());
        let first_kept_chirho = kept_chirho
            .starts_chirho
            .partition_point(|start_chirho| *start_chirho < item_chirho.start_chirho);
        let is_kept_chirho = kept_chirho
            .starts_chirho
            .get(first_kept_chirho)
            .is_some_and(|start_chirho| within_chirho(*start_chirho));
        if refusals_chirho.is_empty()
            && kind_chirho != RowKindChirho::HeaderChirho
            && !is_kept_chirho
        {
            refusals_chirho.push(DROPPED_CHIRHO.into());
        }
        let mut names_chirho: Vec<String> = Vec::new();
        if kind_chirho == RowKindChirho::ValueChirho {
            if refusals_chirho.is_empty() {
                // What the tree binds here. Of a refused declaration the tree holds pieces,
                // and what a piece binds is not what the declaration binds.
                for (start_chirho, name_chirho) in &kept_chirho.binders_chirho {
                    if within_chirho(*start_chirho)
                        && !name_chirho.is_empty()
                        && !names_chirho.contains(name_chirho)
                    {
                        names_chirho.push(name_chirho.clone());
                    }
                }
            }
            if names_chirho.is_empty() {
                names_chirho = written_binders_chirho(&written_chirho);
            }
        }
        if names_chirho.is_empty() {
            names_chirho.push(head_chirho(of_item_chirho, head_ends_chirho(kind_chirho)));
        }
        for name_chirho in names_chirho {
            let mut row_chirho = source_chirho.row_chirho(
                kind_chirho,
                name_chirho,
                (item_chirho.start_chirho, item_chirho.end_chirho),
            );
            row_chirho.row_chirho.refusals_chirho = refusals_chirho.clone();
            rows_chirho.push(row_chirho);
        }
    }

    let mut whole_chirho = Vec::new();
    for fault_chirho in faults_chirho {
        let refusal_chirho = refusal_chirho(fault_chirho);
        let Some((from_chirho, to_chirho)) = fault_chirho.span_chirho else {
            add_chirho(&mut whole_chirho, &refusal_chirho);
            continue;
        };
        let to_chirho = to_chirho.max(from_chirho + 1);
        if rows_chirho
            .iter()
            .any(|row_chirho| row_chirho.meets_chirho(from_chirho, to_chirho))
        {
            continue;
        }
        // It stands between declarations: a pragma of its own, or text the parser left.
        let between_chirho = text_chirho
            .get(from_chirho.min(text_chirho.len())..to_chirho.min(text_chirho.len()))
            .unwrap_or("");
        let kind_chirho = if between_chirho.starts_with("{-#") {
            RowKindChirho::PragmaChirho
        } else {
            RowKindChirho::TextChirho
        };
        let mut alone_chirho = source_chirho.row_chirho(
            kind_chirho,
            shown_chirho(between_chirho),
            (from_chirho, to_chirho),
        );
        alone_chirho.row_chirho.refusals_chirho.push(refusal_chirho);
        rows_chirho.push(alone_chirho);
    }

    // A signature and the clauses it is for are one row.
    rows_chirho.sort_by_key(|row_chirho| row_chirho.ranges_chirho[0].0);
    let mut merged_chirho: Vec<PlacedChirho> = Vec::new();
    for row_chirho in rows_chirho {
        let earlier_chirho = (row_chirho.row_chirho.kind_chirho == RowKindChirho::ValueChirho)
            .then(|| {
                merged_chirho.iter_mut().find(|earlier_chirho| {
                    earlier_chirho.row_chirho.kind_chirho == RowKindChirho::ValueChirho
                        && earlier_chirho.row_chirho.declaration_chirho
                            == row_chirho.row_chirho.declaration_chirho
                })
            })
            .flatten();
        match earlier_chirho {
            Some(earlier_chirho) => {
                earlier_chirho
                    .ranges_chirho
                    .extend(row_chirho.ranges_chirho);
                for refusal_chirho in &row_chirho.row_chirho.refusals_chirho {
                    add_chirho(
                        &mut earlier_chirho.row_chirho.refusals_chirho,
                        refusal_chirho,
                    );
                }
            }
            None => merged_chirho.push(row_chirho),
        }
    }

    if merged_chirho.is_empty() {
        // Blanks and comments and nothing else: a source with nothing to refuse.
        merged_chirho.push(source_chirho.whole_chirho());
    }
    for row_chirho in &mut merged_chirho {
        // Which declarations a refusal of the whole source touches is not known: it is
        // every row's.
        for refusal_chirho in &whole_chirho {
            add_chirho(&mut row_chirho.row_chirho.refusals_chirho, refusal_chirho);
        }
        if row_chirho.row_chirho.refusals_chirho.is_empty() {
            row_chirho.row_chirho.level_chirho = LevelChirho::ParsedChirho;
        }
    }
    merged_chirho
}
