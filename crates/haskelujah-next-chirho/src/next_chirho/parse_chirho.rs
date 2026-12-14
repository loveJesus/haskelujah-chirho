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
    lexer_chirho::{LexerChirho, RawTokenKindChirho},
    pragma_chirho::{
        NAMED_EDITIONS_CHIRHO, PragmaExtensionChirho, pragma_extension_entries_from_text_chirho,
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
}

/// How a source is read.
#[derive(Clone, Copy)]
pub(crate) struct ReadOptionsChirho<'a> {
    /// The pragmas a driver-minted manifest keeps, by their bytes. Home input has none.
    pub permitted_pragmas_chirho: &'a std::collections::BTreeSet<(usize, usize)>,
    pub compiler_source_chirho: bool,
    /// The header was read by `haskelujah-flags` before this reading: its option pragmas are
    /// accounted for, and the caller sets the module's language from that reading.
    pub header_read_chirho: bool,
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
                    | TokenKindChirho::PragmaChirho => continue,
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
            header_read_chirho: false,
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
    let read_chirho = read_chirho(source_chirho, file_chirho, options_chirho, &mut faults_chirho);
    ParseReportChirho {
        faults_chirho: faults_chirho.list_chirho,
        read_chirho: read_chirho.ok(),
    }
}

fn read_chirho(
    source_chirho: &str,
    file_chirho: FileIdChirho,
    options_chirho: ReadOptionsChirho<'_>,
    faults_chirho: &mut FaultsChirho,
) -> Result<ReadSourceChirho, StopChirho> {
    use NextErrorKindChirho::{InvalidChirho, ResourceChirho, UnsupportedChirho};
    if source_chirho.len() > 1 << 20 {
        return Err(faults_chirho.end_chirho(
            ResourceChirho,
            "next source byte ceiling exhausted",
            None,
        ));
    }
    let place_chirho = |token_chirho: &haskelujah_parser_chirho::lexer_chirho::RawTokenChirho| {
        (
            token_chirho.span_chirho.start_chirho().as_usize_chirho(),
            token_chirho.span_chirho.end_chirho().as_usize_chirho(),
        )
    };
    // Error raw tokens are represented as identifiers in the legacy CST API.
    // Check the actual lexer output before that lossy mapping.
    let tokens_chirho = LexerChirho::new_chirho(source_chirho, file_chirho).lex_all_chirho();
    for token_chirho in &tokens_chirho {
        if token_chirho.kind_chirho == RawTokenKindChirho::ErrorChirho {
            faults_chirho.note_chirho(
                InvalidChirho,
                "lexical error",
                Some(place_chirho(token_chirho)),
                None,
            )?;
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
    let mut delimiters_chirho = Vec::new();
    let mut owned_pragmas_chirho = Vec::new();
    // GHC reads LANGUAGE pragmas from the header only: up to the first token that is neither a
    // comment nor a header pragma.
    let mut header_chirho = true;
    let mut language_chirho = Vec::new();
    for token_chirho in &tokens_chirho {
        if !token_chirho.kind_chirho.is_trivia_chirho() {
            header_chirho = false;
        }
        if token_chirho.kind_chirho == RawTokenKindChirho::PragmaChirho {
            let here_chirho = Some(place_chirho(token_chirho));
            let text_chirho = token_chirho.span_chirho.text_chirho(source_chirho);
            let Some(inner_chirho) = text_chirho
                .and_then(|text_chirho| text_chirho.strip_prefix("{-#"))
                .and_then(|text_chirho| text_chirho.strip_suffix("#-}"))
            else {
                header_chirho = false;
                faults_chirho.note_chirho(InvalidChirho, "unterminated pragma", here_chirho, None)?;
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
            if options_chirho.header_read_chirho && header_chirho {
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
                faults_chirho.note_chirho(InvalidChirho, "empty LANGUAGE flag", here_chirho, None)?;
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
        use RawTokenKindChirho::{
            LeftBraceChirho, LeftBracketChirho, LeftParenChirho, RightBraceChirho,
            RightBracketChirho, RightParenChirho,
        };
        match token_chirho.kind_chirho {
            LeftParenChirho => delimiters_chirho.push(RightParenChirho),
            LeftBracketChirho => delimiters_chirho.push(RightBracketChirho),
            LeftBraceChirho => delimiters_chirho.push(RightBraceChirho),
            RightParenChirho | RightBracketChirho | RightBraceChirho => {
                if delimiters_chirho.pop() != Some(token_chirho.kind_chirho) {
                    return Err(faults_chirho.end_chirho(
                        InvalidChirho,
                        "unmatched source delimiter",
                        Some(place_chirho(token_chirho)),
                    ));
                }
            }
            _ => {}
        }
        if delimiters_chirho.len() > 128 {
            return Err(faults_chirho.end_chirho(
                ResourceChirho,
                "next source delimiter depth ceiling exhausted",
                Some(place_chirho(token_chirho)),
            ));
        }
    }
    if !delimiters_chirho.is_empty() {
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
    parsed_chirho.module_chirho.extensions_chirho = header_language_chirho(language_chirho);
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
                    use haskelujah_ast_chirho::decl_chirho::{DeclChirho, UnattachedMemberKindChirho};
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
