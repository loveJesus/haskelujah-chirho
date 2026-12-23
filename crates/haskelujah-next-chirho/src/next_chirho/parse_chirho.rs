// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Reuse the lossless parser, rejecting recovery nodes before the AST lowerer can omit them.
//!
//! One reading serves two callers. The strict entry stops at the first refusal, which is the
//! verdict on a program. The library ladder collects every refusal with the bytes it is about,
//! so each declaration of a source answers for itself.
//! workflow: next-pipeline-chirho/check-and-elaborate-chirho,
//! next-pipeline-chirho/library-ladder-chirho

use super::{NextErrorChirho, NextErrorKindChirho};
use haskelujah_parser_chirho::{
    cst_parser_chirho::ParserChirho,
    lexer_chirho::{LexerChirho, LineTableChirho, RawTokenChirho, RawTokenKindChirho},
    pragma_chirho::{
        NAMED_EDITIONS_CHIRHO, PragmaExtensionChirho, extension_enabled_chirho,
        pragma_extension_entries_from_text_chirho,
    },
};
use haskelujah_span_chirho::FileIdChirho;
#[path = "io_chirho/literals_chirho.rs"]
mod literal_profile_chirho;
use haskelujah_syntax_chirho::{
    cst_chirho::SyntaxKindChirho,
    green_chirho::{GreenElementChirho, GreenNodeChirho},
    token_chirho::TokenKindChirho,
};

/// One refusal of the source reader.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ParseFaultChirho {
    pub kind_chirho: NextErrorKindChirho,
    pub message_chirho: String,
    /// The bytes the refusal is about. `None`: the source as a whole.
    pub span_chirho: Option<(usize, usize)>,
    /// What stands there, where one message covers many things: a pragma's keyword, or the
    /// token at which the parser gave up.
    pub detail_chirho: Option<String>,
}

/// A source the parser read to its end.
pub(crate) struct ReadSourceChirho {
    pub green_chirho: std::sync::Arc<GreenNodeChirho>,
    pub lowered_chirho: haskelujah_parser_chirho::lower_chirho::LoweredModuleChirho,
    pub numeric_chirho: bool,
    pub do_syntax_chirho: bool,
    pub prelude_mentions_chirho: std::collections::BTreeSet<String>,
}

/// What one reading of a source gives.
pub(crate) struct ParseReportChirho {
    /// In the order the reader met them. A strict reading has at most one.
    pub faults_chirho: Vec<ParseFaultChirho>,
    /// Absent when a refusal ended the reading before there was a tree to go on with.
    pub read_chirho: Option<ReadSourceChirho>,
    /// Which file and line each byte came from, as the source's line markers say. The
    /// places of the refusals and of the tree stay bytes of the source as it was given.
    pub lines_chirho: LineTableChirho,
}

/// How a source is read.
#[derive(Clone, Copy)]
pub(crate) struct ReadOptionsChirho<'a> {
    /// The pragmas a driver-minted manifest keeps, by their bytes. Home input has none.
    pub permitted_pragmas_chirho: &'a std::collections::BTreeSet<(usize, usize)>,
    pub compiler_source_chirho: bool,
    /// The module's language where `haskelujah-flags` read the file's header before this
    /// reading, in the order it came into force: the header's option pragmas are accounted
    /// for, and the reading goes by this language. `None`: the reading takes the language
    /// from the header's LANGUAGE pragmas itself.
    pub header_language_chirho: Option<&'a [String]>,
    /// Go on after a refusal that leaves a tree to go on with.
    pub tolerant_chirho: bool,
}

/// The reading stopped: a strict reading at its first refusal, any reading at one that leaves
/// nothing to go on with.
struct StopChirho;

struct FaultsChirho {
    tolerant_chirho: bool,
    list_chirho: Vec<ParseFaultChirho>,
}

impl FaultsChirho {
    /// A refusal about some bytes, after which the rest of the source can still be read.
    fn note_chirho(
        &mut self,
        kind_chirho: NextErrorKindChirho,
        message_chirho: &str,
        span_chirho: Option<(usize, usize)>,
        detail_chirho: Option<String>,
    ) -> Result<(), StopChirho> {
        self.list_chirho.push(ParseFaultChirho {
            kind_chirho,
            message_chirho: message_chirho.into(),
            span_chirho,
            detail_chirho,
        });
        if self.tolerant_chirho {
            Ok(())
        } else {
            Err(StopChirho)
        }
    }

    /// A refusal that ends the reading. The ceilings are among them: they bound the work done
    /// on any input, so nothing is tried past one.
    fn end_chirho(
        &mut self,
        kind_chirho: NextErrorKindChirho,
        message_chirho: &str,
        span_chirho: Option<(usize, usize)>,
    ) -> StopChirho {
        self.list_chirho.push(ParseFaultChirho {
            kind_chirho,
            message_chirho: message_chirho.into(),
            span_chirho,
            detail_chirho: None,
        });
        StopChirho
    }
}

/// The token at which the parser gave up, for telling one recovery from another: a word,
/// sign or bracket as written, and only the kind of a name or literal.
fn stopped_at_chirho(node_chirho: &GreenNodeChirho) -> Option<String> {
    for child_chirho in node_chirho.children_chirho() {
        match child_chirho {
            GreenElementChirho::NodeChirho(child_chirho) => {
                if let Some(found_chirho) = stopped_at_chirho(child_chirho) {
                    return Some(found_chirho);
                }
            }
            GreenElementChirho::TokenChirho(token_chirho) => {
                let shown_chirho = match token_chirho.kind_chirho() {
                    TokenKindChirho::WhitespaceTriviaChirho
                    | TokenKindChirho::LineCommentTriviaChirho
                    | TokenKindChirho::BlockCommentTriviaChirho
                    | TokenKindChirho::DocCommentTriviaChirho
                    | TokenKindChirho::PragmaChirho
                    | TokenKindChirho::LineMarkerTriviaChirho => continue,
                    TokenKindChirho::VarIdChirho | TokenKindChirho::QualifiedVarIdChirho => {
                        "a name"
                    }
                    TokenKindChirho::ConIdChirho | TokenKindChirho::QualifiedConIdChirho => {
                        "a capitalised name"
                    }
                    TokenKindChirho::IntegerLiteralChirho
                    | TokenKindChirho::FloatLiteralChirho
                    | TokenKindChirho::CharLiteralChirho
                    | TokenKindChirho::StringLiteralChirho => "a literal",
                    _ if token_chirho.text_chirho().is_empty() => continue,
                    _ => token_chirho.text_chirho(),
                };
                return Some(shown_chirho.chars().take(24).collect());
            }
        }
    }
    None
}

/// The pragmas GHC reads a file's flags from. No other pragma leaves the header open.
fn header_pragma_chirho(keyword_chirho: &str) -> bool {
    matches!(
        keyword_chirho,
        "LANGUAGE" | "OPTIONS_GHC" | "OPTIONS" | "OPTIONS_HADDOCK" | "INCLUDE"
    )
}

#[cfg(test)]
pub(super) fn parse_chirho(
    source_chirho: &str,
    file_chirho: FileIdChirho,
) -> Result<haskelujah_parser_chirho::lower_chirho::LoweredModuleChirho, NextErrorChirho> {
    parse_with_dependencies_chirho(source_chirho, file_chirho)
        .map(|(parsed_chirho, _, _, _)| parsed_chirho)
}

pub(super) fn parse_with_dependencies_chirho(
    source_chirho: &str,
    file_chirho: FileIdChirho,
) -> Result<
    (
        haskelujah_parser_chirho::lower_chirho::LoweredModuleChirho,
        bool,
        bool,
        std::collections::BTreeSet<String>,
    ),
    NextErrorChirho,
> {
    parse_with_permitted_pragmas_chirho(source_chirho, file_chirho, &Default::default(), false)
}

/// The module's language as hir reads it: the last edition the header names, by its name, then
/// every written flag in source order. The parser's own list spells `GHC2021` out as the flags
/// it implies, which read as a changed profile where the header only names the default.
fn header_language_chirho(entries_chirho: Vec<PragmaExtensionChirho>) -> Vec<String> {
    let mut edition_chirho = None;
    let mut written_chirho = Vec::new();
    for entry_chirho in entries_chirho {
        match entry_chirho.edition_chirho {
            Some(named_chirho) => edition_chirho = Some(named_chirho.to_string()),
            None if NAMED_EDITIONS_CHIRHO.contains(&entry_chirho.name_chirho.as_str()) => {
                edition_chirho = Some(entry_chirho.name_chirho)
            }
            None => written_chirho.push(entry_chirho.name_chirho),
        }
    }
    edition_chirho.into_iter().chain(written_chirho).collect()
}

/// Called only by the driver-minted manifest source path. Home input supplies no ranges.
pub(crate) fn parse_with_permitted_pragmas_chirho(
    source_chirho: &str,
    file_chirho: FileIdChirho,
    permitted_pragmas_chirho: &std::collections::BTreeSet<(usize, usize)>,
    compiler_source_chirho: bool,
) -> Result<
    (
        haskelujah_parser_chirho::lower_chirho::LoweredModuleChirho,
        bool,
        bool,
        std::collections::BTreeSet<String>,
    ),
    NextErrorChirho,
> {
    let report_chirho = read_source_chirho(
        source_chirho,
        file_chirho,
        ReadOptionsChirho {
            permitted_pragmas_chirho,
            compiler_source_chirho,
            header_language_chirho: None,
            tolerant_chirho: false,
        },
    );
    match (
        report_chirho.faults_chirho.into_iter().next(),
        report_chirho.read_chirho,
    ) {
        (Some(fault_chirho), _) => Err(NextErrorChirho::new_chirho(
            fault_chirho.kind_chirho,
            fault_chirho.message_chirho,
        )),
        (None, Some(read_chirho)) => Ok((
            read_chirho.lowered_chirho,
            read_chirho.numeric_chirho,
            read_chirho.do_syntax_chirho,
            read_chirho.prelude_mentions_chirho,
        )),
        (None, None) => Err(NextErrorChirho::new_chirho(
            NextErrorKindChirho::InvalidChirho,
            "the source reader ended without a result",
        )),
    }
}

/// Reads one source: every refusal the options ask for, and the tree when there is one.
// workflow: next-pipeline-chirho/library-ladder-chirho (reading a source)
pub(crate) fn read_source_chirho(
    source_chirho: &str,
    file_chirho: FileIdChirho,
    options_chirho: ReadOptionsChirho<'_>,
) -> ParseReportChirho {
    let mut faults_chirho = FaultsChirho {
        tolerant_chirho: options_chirho.tolerant_chirho,
        list_chirho: Vec::new(),
    };
    let mut lines_chirho = LineTableChirho::default();
    let read_chirho = read_chirho(
        source_chirho,
        file_chirho,
        options_chirho,
        &mut faults_chirho,
        &mut lines_chirho,
    );
    ParseReportChirho {
        faults_chirho: faults_chirho.list_chirho,
        read_chirho: read_chirho.ok(),
        lines_chirho,
    }
}

/// The bytes of a token.
fn place_chirho(token_chirho: &RawTokenChirho) -> (usize, usize) {
    (
        token_chirho.span_chirho.start_chirho().as_usize_chirho(),
        token_chirho.span_chirho.end_chirho().as_usize_chirho(),
    )
}

/// What GHC's lexer makes of a `#` beside a bracket, which depends on the language. The
/// reused lexer is told of no language: it reads `(#` as the opening of an unboxed tuple or
/// sum wherever the text behind it allows that, and `#)` as its close.
#[derive(Clone, Copy)]
struct HashRulesChirho {
    /// `(#` and `#)` are brackets: UnboxedTuples or UnboxedSums is on.
    unboxed_chirho: bool,
    /// A `#` behind a name or a literal belongs to it: MagicHash is on.
    magic_hash_chirho: bool,
    /// Three quotes open a multiline string: MultilineStrings is on.
    multiline_strings_chirho: bool,
}

/// The brackets of a source, paired as GHC pairs them under the source's language.
// workflow: next-pipeline-chirho/check-and-elaborate-chirho (brackets)
#[derive(Default)]
struct BracketsChirho<'a> {
    /// What closes each open bracket, and whether a round one was opened as `(#`.
    open_chirho: Vec<(RawTokenKindChirho, bool)>,
    /// The token before, a blank or a comment as much as any other: its kind, its text
    /// and its bytes. Tokens leave no byte between them.
    before_chirho: Option<(RawTokenKindChirho, &'a str, (usize, usize))>,
}

const UNMATCHED_CHIRHO: &str = "unmatched source delimiter";

impl<'a> BracketsChirho<'a> {
    fn token_chirho(
        &mut self,
        token_chirho: &RawTokenChirho,
        text_chirho: &'a str,
        rules_chirho: HashRulesChirho,
        faults_chirho: &mut FaultsChirho,
    ) -> Result<(), StopChirho> {
        use NextErrorKindChirho::{InvalidChirho, ResourceChirho, UnsupportedChirho};
        use RawTokenKindChirho::{
            LeftBraceChirho, LeftBracketChirho, LeftParenChirho, RightBraceChirho,
            RightBracketChirho, RightParenChirho, VarSymChirho,
        };
        let kind_chirho = token_chirho.kind_chirho;
        let here_chirho = place_chirho(token_chirho);
        let before_chirho = self
            .before_chirho
            .replace((kind_chirho, text_chirho, here_chirho));
        let plain_close_chirho = kind_chirho == RightParenChirho && text_chirho == ")";
        match before_chirho {
            // With neither extension on GHC reads a bracket and an operator. `(#)` is that
            // operator between brackets, which the reused parser reads as GHC does.
            Some((LeftParenChirho, "(#", opened_chirho))
                if !rules_chirho.unboxed_chirho && !plain_close_chirho =>
            {
                faults_chirho.note_chirho(
                    UnsupportedChirho,
                    "next reads `(#` as an unboxed bracket, which GHC does only under UnboxedTuples or UnboxedSums",
                    Some(opened_chirho),
                    None,
                )?;
            }
            // The reused lexer reads three quotes as an empty string and the start of another.
            Some((RawTokenKindChirho::StringLitChirho, "\"\"", opened_chirho))
                if rules_chirho.multiline_strings_chirho
                    && kind_chirho == RawTokenKindChirho::StringLitChirho =>
            {
                faults_chirho.note_chirho(
                    UnsupportedChirho,
                    haskelujah_parser_chirho::lexer_chirho::MULTILINE_STRING_UNREAD_CHIRHO,
                    Some(opened_chirho),
                    None,
                )?;
            }
            // Under either extension GHC reads `(#` here, and `#)` there, as brackets that
            // nothing answers. The reused lexer read an operator beside a bracket.
            Some((LeftParenChirho, "(", _))
                if rules_chirho.unboxed_chirho
                    && kind_chirho == VarSymChirho
                    && text_chirho.starts_with('#') =>
            {
                return Err(faults_chirho.end_chirho(
                    InvalidChirho,
                    UNMATCHED_CHIRHO,
                    Some(here_chirho),
                ));
            }
            Some((VarSymChirho, "#", _)) if rules_chirho.unboxed_chirho && plain_close_chirho => {
                return Err(faults_chirho.end_chirho(
                    InvalidChirho,
                    UNMATCHED_CHIRHO,
                    Some(here_chirho),
                ));
            }
            // Under MagicHash the `#` ends the name or literal before it, and the `)` that
            // is left does not close an unboxed bracket.
            Some((
                RawTokenKindChirho::VarIdChirho
                | RawTokenKindChirho::ConIdChirho
                | RawTokenKindChirho::QualifiedIdChirho
                | RawTokenKindChirho::IntLitChirho
                | RawTokenKindChirho::FloatLitChirho
                | RawTokenKindChirho::CharLitChirho
                | RawTokenKindChirho::StringLitChirho,
                _,
                _,
            )) if rules_chirho.unboxed_chirho
                && rules_chirho.magic_hash_chirho
                && kind_chirho == RightParenChirho
                && text_chirho == "#)" =>
            {
                return Err(faults_chirho.end_chirho(
                    InvalidChirho,
                    UNMATCHED_CHIRHO,
                    Some(here_chirho),
                ));
            }
            _ => {}
        }
        match kind_chirho {
            LeftParenChirho => self
                .open_chirho
                .push((RightParenChirho, text_chirho == "(#")),
            LeftBracketChirho => self.open_chirho.push((RightBracketChirho, false)),
            LeftBraceChirho => self.open_chirho.push((RightBraceChirho, false)),
            RightParenChirho | RightBracketChirho | RightBraceChirho => {
                let answered_chirho = match self.open_chirho.pop() {
                    Some((close_chirho, _)) if close_chirho != kind_chirho => false,
                    // `(#` wants `#)` and `(` wants `)` where GHC reads both as brackets.
                    Some((_, unboxed_chirho)) => {
                        !rules_chirho.unboxed_chirho
                            || kind_chirho != RightParenChirho
                            || unboxed_chirho == (text_chirho == "#)")
                    }
                    None => false,
                };
                if !answered_chirho {
                    return Err(faults_chirho.end_chirho(
                        InvalidChirho,
                        UNMATCHED_CHIRHO,
                        Some(here_chirho),
                    ));
                }
            }
            _ => {}
        }
        if self.open_chirho.len() > 128 {
            return Err(faults_chirho.end_chirho(
                ResourceChirho,
                "next source delimiter depth ceiling exhausted",
                Some(here_chirho),
            ));
        }
        Ok(())
    }
}

fn read_chirho(
    source_chirho: &str,
    file_chirho: FileIdChirho,
    options_chirho: ReadOptionsChirho<'_>,
    faults_chirho: &mut FaultsChirho,
    lines_chirho: &mut LineTableChirho,
) -> Result<ReadSourceChirho, StopChirho> {
    use NextErrorKindChirho::{InvalidChirho, ResourceChirho, UnsupportedChirho};
    if source_chirho.len() > 1 << 20 {
        return Err(faults_chirho.end_chirho(
            ResourceChirho,
            "next source byte ceiling exhausted",
            None,
        ));
    }
    // Error raw tokens are represented as identifiers in the legacy CST API.
    // Check the actual lexer output before that lossy mapping.
    let mut lexer_chirho = LexerChirho::new_chirho(source_chirho, file_chirho);
    let tokens_chirho = lexer_chirho.lex_all_chirho();
    *lines_chirho = LineTableChirho::new_chirho(source_chirho, lexer_chirho.markers_chirho());
    for token_chirho in &tokens_chirho {
        if token_chirho.kind_chirho == RawTokenKindChirho::ErrorChirho {
            let here_chirho = place_chirho(token_chirho);
            // Text GHC's lexer reads and the reused one does not yet is no error of the
            // source's.
            match lexer_chirho.unread_reason_chirho(here_chirho.0) {
                Some(reason_chirho) => faults_chirho.note_chirho(
                    UnsupportedChirho,
                    reason_chirho,
                    Some(here_chirho),
                    None,
                )?,
                None => faults_chirho.note_chirho(
                    InvalidChirho,
                    "lexical error",
                    Some(here_chirho),
                    None,
                )?,
            }
        }
    }
    for token_chirho in &tokens_chirho {
        if token_chirho.kind_chirho == RawTokenKindChirho::RecChirho {
            faults_chirho.note_chirho(
                UnsupportedChirho,
                "recursive statements require the RecursiveDo semantics",
                Some(place_chirho(token_chirho)),
                None,
            )?;
        }
    }
    for token_chirho in &tokens_chirho {
        if matches!(
            token_chirho.kind_chirho,
            RawTokenKindChirho::StringLitChirho | RawTokenKindChirho::CharLitChirho
        ) && let Err(error_chirho) = literal_profile_chirho::validate_chirho(
            token_chirho
                .span_chirho
                .text_chirho(source_chirho)
                .unwrap_or(""),
            token_chirho.kind_chirho == RawTokenKindChirho::StringLitChirho,
        ) {
            faults_chirho.note_chirho(
                error_chirho.kind_chirho,
                &error_chirho.message_chirho,
                Some(place_chirho(token_chirho)),
                None,
            )?;
        }
    }
    // The reused parser can retain a missing closing delimiter without an ErrorNode.
    // Balance actual lexer tokens, so comments and literal contents do not affect it.
    let mut brackets_chirho = BracketsChirho::default();
    // Known at the first token that is no comment, which ends the header.
    let mut hash_rules_chirho: Option<HashRulesChirho> = None;
    let mut owned_pragmas_chirho = Vec::new();
    // GHC reads LANGUAGE pragmas from the header only: up to the first token that is neither a
    // comment nor a header pragma.
    let mut header_chirho = true;
    let mut language_chirho = Vec::new();
    for token_chirho in &tokens_chirho {
        if !token_chirho.kind_chirho.is_trivia_chirho() {
            header_chirho = false;
        }
        if !header_chirho {
            // The header is over, so its language is whole. Every token behind it is
            // looked at, a pragma among them: the brackets go by what stands beside what.
            let rules_chirho = *hash_rules_chirho.get_or_insert_with(|| {
                let written_chirho: Vec<String>;
                let words_chirho: &[String] = match options_chirho.header_language_chirho {
                    Some(read_before_chirho) => read_before_chirho,
                    None => {
                        written_chirho = language_chirho
                            .iter()
                            .map(|entry_chirho: &PragmaExtensionChirho| {
                                entry_chirho.name_chirho.clone()
                            })
                            .collect();
                        &written_chirho
                    }
                };
                let in_force_chirho = |extension_chirho: &str| {
                    extension_enabled_chirho(words_chirho, extension_chirho)
                };
                HashRulesChirho {
                    unboxed_chirho: in_force_chirho("UnboxedTuples")
                        || in_force_chirho("UnboxedSums"),
                    magic_hash_chirho: in_force_chirho("MagicHash"),
                    multiline_strings_chirho: in_force_chirho("MultilineStrings"),
                }
            });
            brackets_chirho.token_chirho(
                token_chirho,
                token_chirho
                    .span_chirho
                    .text_chirho(source_chirho)
                    .unwrap_or(""),
                rules_chirho,
                faults_chirho,
            )?;
        }
        if token_chirho.kind_chirho == RawTokenKindChirho::PragmaChirho {
            let here_chirho = Some(place_chirho(token_chirho));
            let text_chirho = token_chirho.span_chirho.text_chirho(source_chirho);
            let Some(inner_chirho) = text_chirho
                .and_then(|text_chirho| text_chirho.strip_prefix("{-#"))
                .and_then(|text_chirho| text_chirho.strip_suffix("#-}"))
            else {
                header_chirho = false;
                faults_chirho.note_chirho(
                    InvalidChirho,
                    "unterminated pragma",
                    here_chirho,
                    None,
                )?;
                continue;
            };
            let inner_chirho = inner_chirho.trim();
            let Some((keyword_chirho, flags_chirho)) = inner_chirho.split_once(char::is_whitespace)
            else {
                header_chirho = false;
                faults_chirho.note_chirho(
                    UnsupportedChirho,
                    "next does not implement this pragma",
                    here_chirho,
                    Some(inner_chirho.chars().take(24).collect()),
                )?;
                continue;
            };
            header_chirho &= header_pragma_chirho(keyword_chirho);
            if matches!(keyword_chirho, "MINIMAL" | "INLINE") {
                owned_pragmas_chirho.push((token_chirho.span_chirho, keyword_chirho));
                continue;
            }
            if keyword_chirho == "NOINLINE"
                && options_chirho
                    .permitted_pragmas_chirho
                    .contains(&place_chirho(token_chirho))
            {
                continue;
            }
            if options_chirho.header_language_chirho.is_some() && header_chirho {
                // Read with the file's flags before this reading, the language among them.
                continue;
            }
            if keyword_chirho != "LANGUAGE" {
                faults_chirho.note_chirho(
                    UnsupportedChirho,
                    "next does not yet check this pragma; ignored pragma bodies cannot establish acceptance",
                    here_chirho,
                    Some(keyword_chirho.chars().take(24).collect()),
                )?;
                continue;
            }
            if flags_chirho
                .split(',')
                .any(|flag_chirho| flag_chirho.trim().is_empty())
            {
                faults_chirho.note_chirho(
                    InvalidChirho,
                    "empty LANGUAGE flag",
                    here_chirho,
                    None,
                )?;
                continue;
            }
            if !header_chirho {
                // GHC warns and ignores it. The reused parser has already applied it.
                faults_chirho.note_chirho(
                    UnsupportedChirho,
                    "next does not model a LANGUAGE pragma placed after the module header",
                    here_chirho,
                    None,
                )?;
                continue;
            }
            language_chirho.extend(pragma_extension_entries_from_text_chirho(
                text_chirho.unwrap_or(""),
            ));
            continue;
        }
    }
    if !brackets_chirho.open_chirho.is_empty() {
        return Err(faults_chirho.end_chirho(InvalidChirho, "unclosed source delimiter", None));
    }
    let green_chirho = ParserChirho::new_chirho(source_chirho, file_chirho).parse_chirho();
    // Each node with its depth and the byte it starts at.
    let mut work_chirho = vec![(green_chirho.as_ref(), 0_usize, 0_usize)];
    let mut nodes_chirho = 0_usize;
    let mut syntax_fixities_chirho = 0_usize;
    let mut nested_fixities_chirho = Vec::new();
    let mut negation_chirho = false;
    let mut prelude_mentions_chirho = std::collections::BTreeSet::new();
    while let Some((node_chirho, depth_chirho, start_chirho)) = work_chirho.pop() {
        nodes_chirho += 1;
        let here_chirho = Some((start_chirho, start_chirho + node_chirho.text_len_chirho()));
        if node_chirho.kind_chirho() == SyntaxKindChirho::FixityDeclChirho {
            syntax_fixities_chirho += 1;
            if depth_chirho > 1 {
                nested_fixities_chirho.push(here_chirho);
            }
        }
        negation_chirho |= node_chirho.kind_chirho() == SyntaxKindChirho::NegateExprChirho;
        // A loading hint only: identities still require pinned facade routes and checked exports.
        if matches!(
            node_chirho.kind_chirho(),
            SyntaxKindChirho::NameExprChirho
                | SyntaxKindChirho::InfixExprChirho
                | SyntaxKindChirho::ConTypeChirho
                | SyntaxKindChirho::ContextChirho
                | SyntaxKindChirho::ImportSpecChirho
                | SyntaxKindChirho::ExportSpecChirho
                | SyntaxKindChirho::InstanceDeclChirho
        ) {
            for child_chirho in node_chirho.children_chirho() {
                if let GreenElementChirho::TokenChirho(token_chirho) = child_chirho {
                    prelude_mentions_chirho.insert(token_chirho.text_chirho().to_string());
                }
            }
        }
        if nodes_chirho > 1 << 20 || depth_chirho > 256 {
            return Err(faults_chirho.end_chirho(
                ResourceChirho,
                "next syntax node/depth ceiling exhausted",
                None,
            ));
        }
        if node_chirho.kind_chirho() == SyntaxKindChirho::ErrorNodeChirho {
            faults_chirho.note_chirho(
                if owned_pragmas_chirho.is_empty() {
                    InvalidChirho
                } else {
                    UnsupportedChirho
                },
                "parse error or unsupported pragma position; recovered syntax is never accepted by next",
                here_chirho,
                stopped_at_chirho(node_chirho),
            )?;
            // One refusal for the whole recovered stretch.
            continue;
        }
        if node_chirho.kind_chirho() == SyntaxKindChirho::ImportDeclChirho
            && node_chirho.children_chirho().iter().any(|child_chirho| {
                matches!(
                    child_chirho, GreenElementChirho::TokenChirho(token_chirho)
                    if token_chirho.kind_chirho() == TokenKindChirho::StringLiteralChirho
                )
            })
        {
            faults_chirho.note_chirho(
                UnsupportedChirho,
                "next needs a defining unit for a package-qualified import",
                here_chirho,
                None,
            )?;
        }
        // Offsets are taken in source order; the walk itself keeps its order.
        let mut child_start_chirho = start_chirho;
        for child_chirho in node_chirho.children_chirho() {
            if let GreenElementChirho::NodeChirho(child_chirho) = child_chirho {
                work_chirho.push((child_chirho.as_ref(), depth_chirho + 1, child_start_chirho));
            }
            child_start_chirho += child_chirho.text_len_chirho();
        }
    }
    if green_chirho.text_len_chirho() != source_chirho.len() {
        return Err(faults_chirho.end_chirho(
            InvalidChirho,
            "parser did not retain the complete source",
            None,
        ));
    }
    let mut parsed_chirho =
        haskelujah_parser_chirho::lower_chirho::lower_module_with_integer_literals_chirho(
            &green_chirho,
            file_chirho,
        );
    parsed_chirho.module_chirho.extensions_chirho = match options_chirho.header_language_chirho {
        Some(language_chirho) => language_chirho.to_vec(),
        None => header_language_chirho(language_chirho),
    };
    if !tokens_chirho
        .iter()
        .any(|token_chirho| token_chirho.kind_chirho == RawTokenKindChirho::ModuleChirho)
    {
        // Haskell's implicit header exports only main, rather than every helper.
        parsed_chirho.module_chirho.exports_chirho = Some(vec![
            haskelujah_ast_chirho::module_chirho::ExportSpecChirho::VarChirho(
                haskelujah_ast_chirho::name_chirho::NameChirho::RawChirho(
                    haskelujah_ast_chirho::name_chirho::RawNameChirho::unqualified_chirho(
                        "main",
                        haskelujah_span_chirho::SpanChirho::DUMMY_CHIRHO,
                    ),
                ),
            ),
        ]);
    }
    let represented_fixities_chirho = parsed_chirho
        .module_chirho
        .decls_chirho
        .iter()
        .filter(|declaration_chirho| {
            matches!(
                declaration_chirho,
                haskelujah_ast_chirho::decl_chirho::DeclChirho::FixityDeclChirho { .. }
            )
        })
        .count();
    if represented_fixities_chirho != syntax_fixities_chirho {
        // The ones below the top level are the ones the tree does not keep.
        if nested_fixities_chirho.is_empty() {
            nested_fixities_chirho.push(None);
        }
        for here_chirho in nested_fixities_chirho {
            faults_chirho.note_chirho(
                UnsupportedChirho,
                "scoped or unretained fixity declarations need their own checked binding group",
                here_chirho,
                None,
            )?;
        }
    }
    for (span_chirho, keyword_chirho) in owned_pragmas_chirho {
        let owned_chirho =
            parsed_chirho
                .module_chirho
                .decls_chirho
                .iter()
                .any(|declaration_chirho| {
                    use haskelujah_ast_chirho::decl_chirho::{
                        DeclChirho, UnattachedMemberKindChirho,
                    };
                    match declaration_chirho {
                        DeclChirho::ClassDeclChirho {
                            unattached_members_chirho,
                            ..
                        } => unattached_members_chirho
                            .iter()
                            .any(|account_chirho| account_chirho.span_chirho == span_chirho),
                        DeclChirho::InstanceDeclChirho {
                            unattached_members_chirho,
                            ..
                        } if options_chirho.compiler_source_chirho => {
                            unattached_members_chirho.iter().any(|account_chirho| {
                                account_chirho.span_chirho == span_chirho
                                    && account_chirho.kind_chirho
                                        == UnattachedMemberKindChirho::InlinePragmaChirho
                            })
                        }
                        _ => false,
                    }
                });
        if !owned_chirho {
            faults_chirho.note_chirho(
                UnsupportedChirho,
                "MINIMAL/INLINE pragma has no supported class owner",
                Some((
                    span_chirho.start_chirho().as_usize_chirho(),
                    span_chirho.end_chirho().as_usize_chirho(),
                )),
                Some(keyword_chirho.into()),
            )?;
        }
    }
    let numeric_chirho = (negation_chirho || !parsed_chirho.integer_literals_chirho.is_empty())
        && !parsed_chirho
            .module_chirho
            .extensions_chirho
            .iter()
            .any(|flag_chirho| flag_chirho == "RebindableSyntax");
    let do_syntax_chirho = tokens_chirho
        .iter()
        .any(|token_chirho| token_chirho.kind_chirho == RawTokenKindChirho::DoChirho);
    Ok(ReadSourceChirho {
        green_chirho,
        lowered_chirho: parsed_chirho,
        numeric_chirho,
        do_syntax_chirho,
        prelude_mentions_chirho,
    })
}
