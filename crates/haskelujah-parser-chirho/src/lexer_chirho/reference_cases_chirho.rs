// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Sources GHC 9.14.1 was asked about, with what it answered: the cases the tests of this
//! lexer, and of the readers built on it, are held against. The tables are kept in this
//! crate's `reference-chirho` folder, where `source_cases_chirho.py` asks GHC for the
//! answers again. No test runs GHC.
//! workflow: next-pipeline-chirho/sources-chirho/line-markers-chirho

/// Line markers and `LINE` pragmas, with the lines the lexer passes over.
pub const LINE_MARKER_CASES_CHIRHO: &str =
    include_str!("../../reference-chirho/line-marker-cases-chirho.tsv");

/// `(#` and `#)` beside operators and names, with and without the extensions that make
/// them brackets.
pub const HASH_BRACKET_CASES_CHIRHO: &str =
    include_str!("../../reference-chirho/hash-bracket-cases-chirho.tsv");

/// String and character literals at line ends, with gaps, blanks, characters outside
/// ASCII and the three quotes of a multiline string.
pub const LITERAL_LINE_CASES_CHIRHO: &str =
    include_str!("../../reference-chirho/literal-line-cases-chirho.tsv");

/// What GHC did with one source.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GhcAnswerChirho {
    /// It read and checked the source.
    AcceptedChirho,
    /// Its lexer refused the source.
    LexicalErrorChirho,
    /// Its parser refused the source.
    ParseErrorChirho,
    /// A later stage refused the source, which its lexer and parser read.
    LaterErrorChirho,
}

/// One case of a table.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GhcCaseChirho {
    pub answer_chirho: GhcAnswerChirho,
    /// Where GHC reports its first error: the file as it names it and the line. The file
    /// is `None` where GHC names the case's own file, which no line marker renamed.
    pub place_chirho: Option<(Option<String>, u64)>,
    pub name_chirho: &'static str,
    pub source_chirho: String,
}

/// The name GHC knows a case's own file by.
const OWN_FILE_CHIRHO: &str = "CaseChirho.hs";

/// The text a column of a table stands for.
fn unwritten_chirho(written_chirho: &str) -> String {
    let mut text_chirho = String::new();
    let mut characters_chirho = written_chirho.chars();
    while let Some(character_chirho) = characters_chirho.next() {
        if character_chirho != '\\' {
            text_chirho.push(character_chirho);
            continue;
        }
        text_chirho.push(match characters_chirho.next() {
            Some('n') => '\n',
            Some('r') => '\r',
            Some('t') => '\t',
            Some('\\') => '\\',
            other_chirho => panic!("the tables have no escape {other_chirho:?}"),
        });
    }
    text_chirho
}

/// The cases of a table of this module.
///
/// # Panics
///
/// When the table is not one `source_cases_chirho.py` wrote.
pub fn cases_chirho(table_chirho: &'static str) -> Vec<GhcCaseChirho> {
    table_chirho
        .lines()
        .map(|line_chirho| {
            let columns_chirho: Vec<&'static str> = line_chirho.split('\t').collect();
            let [said_chirho, place_chirho, name_chirho, source_chirho] = columns_chirho[..] else {
                panic!("a case has four columns: {line_chirho}");
            };
            let answer_chirho = match said_chirho {
                "ok" => GhcAnswerChirho::AcceptedChirho,
                "lexical" => GhcAnswerChirho::LexicalErrorChirho,
                "parse" => GhcAnswerChirho::ParseErrorChirho,
                "other" => GhcAnswerChirho::LaterErrorChirho,
                _ => panic!("no answer of GHC's: {line_chirho}"),
            };
            let place_chirho = (place_chirho != "-").then(|| {
                let place_chirho = unwritten_chirho(place_chirho);
                let (file_chirho, line_chirho) =
                    place_chirho.rsplit_once(':').expect("a file and a line");
                (
                    (file_chirho != OWN_FILE_CHIRHO).then(|| file_chirho.to_owned()),
                    line_chirho.parse().expect("a line number"),
                )
            });
            GhcCaseChirho {
                answer_chirho,
                place_chirho,
                name_chirho,
                source_chirho: unwritten_chirho(source_chirho),
            }
        })
        .collect()
}
