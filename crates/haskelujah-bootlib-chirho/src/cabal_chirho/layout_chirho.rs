// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! The lines of a cabal file as a tree of fields and sections, by indentation.
//!
//! A line that starts with a field name and a colon is a field, and the lines indented
//! deeper than it continue its value. Any other line opens a section (`Library`,
//! `Flag name`, `if condition`, `else`), and the lines indented deeper than it are its
//! body. Lines that start with `--` are comments wherever they stand.
//! workflow: next-pipeline-chirho/sources-chirho/boot-libraries-chirho

use super::CabalErrorChirho;

pub(super) enum NodeChirho<'a> {
    FieldChirho(FieldChirho<'a>),
    SectionChirho(SectionChirho<'a>),
}

pub(super) struct FieldChirho<'a> {
    pub(super) line_chirho: u32,
    /// In lower case: cabal's field names do not tell case apart.
    pub(super) name_chirho: String,
    /// The lines of the value, without the space around them and without empty ones.
    pub(super) values_chirho: Vec<&'a str>,
}

pub(super) struct SectionChirho<'a> {
    pub(super) line_chirho: u32,
    /// The first word of the line, in lower case.
    pub(super) keyword_chirho: String,
    /// The rest of the line.
    pub(super) argument_chirho: &'a str,
    pub(super) body_chirho: Vec<NodeChirho<'a>>,
}

struct LineChirho<'a> {
    number_chirho: u32,
    indent_chirho: usize,
    text_chirho: &'a str,
}

fn error_chirho(line_chirho: u32, message_chirho: &str) -> CabalErrorChirho {
    CabalErrorChirho {
        line_chirho,
        message_chirho: message_chirho.to_owned(),
    }
}

/// The field name and the rest of the line, when the line is a field.
fn field_chirho(text_chirho: &str) -> Option<(String, &str)> {
    let (name_chirho, rest_chirho) = text_chirho.split_once(':')?;
    let name_chirho = name_chirho.trim_end();
    let is_name_chirho = name_chirho
        .starts_with(|first_chirho: char| first_chirho.is_ascii_alphabetic())
        && name_chirho.chars().all(|character_chirho| {
            character_chirho.is_ascii_alphanumeric()
                || character_chirho == '-'
                || character_chirho == '_'
        });
    is_name_chirho.then(|| (name_chirho.to_ascii_lowercase(), rest_chirho.trim()))
}

/// The nodes whose lines are indented by exactly `indent_chirho`, from `position_chirho` on.
fn block_chirho<'a>(
    lines_chirho: &[LineChirho<'a>],
    position_chirho: &mut usize,
    indent_chirho: usize,
) -> Result<Vec<NodeChirho<'a>>, CabalErrorChirho> {
    let mut nodes_chirho = Vec::new();
    while let Some(line_chirho) = lines_chirho.get(*position_chirho) {
        if line_chirho.indent_chirho < indent_chirho {
            break;
        }
        if line_chirho.indent_chirho > indent_chirho {
            return Err(error_chirho(
                line_chirho.number_chirho,
                "the line is indented differently from the block it stands in",
            ));
        }
        *position_chirho += 1;
        if let Some((name_chirho, rest_chirho)) = field_chirho(line_chirho.text_chirho) {
            let mut values_chirho = Vec::new();
            if !rest_chirho.is_empty() {
                values_chirho.push(rest_chirho);
            }
            while let Some(next_chirho) = lines_chirho
                .get(*position_chirho)
                .filter(|next_chirho| next_chirho.indent_chirho > indent_chirho)
            {
                values_chirho.push(next_chirho.text_chirho);
                *position_chirho += 1;
            }
            nodes_chirho.push(NodeChirho::FieldChirho(FieldChirho {
                line_chirho: line_chirho.number_chirho,
                name_chirho,
                values_chirho,
            }));
            continue;
        }
        if line_chirho.text_chirho.contains(['{', '}']) {
            return Err(error_chirho(
                line_chirho.number_chirho,
                "sections written with braces are not supported",
            ));
        }
        let (keyword_chirho, argument_chirho) = line_chirho
            .text_chirho
            .split_once(' ')
            .unwrap_or((line_chirho.text_chirho, ""));
        let body_chirho = match lines_chirho.get(*position_chirho) {
            Some(next_chirho) if next_chirho.indent_chirho > indent_chirho => {
                block_chirho(lines_chirho, position_chirho, next_chirho.indent_chirho)?
            }
            _ => Vec::new(),
        };
        nodes_chirho.push(NodeChirho::SectionChirho(SectionChirho {
            line_chirho: line_chirho.number_chirho,
            keyword_chirho: keyword_chirho.to_ascii_lowercase(),
            argument_chirho: argument_chirho.trim(),
            body_chirho,
        }));
    }
    Ok(nodes_chirho)
}

// workflow: next-pipeline-chirho/sources-chirho/boot-libraries-chirho (reading a cabal file)
pub(super) fn parse_chirho(text_chirho: &str) -> Result<Vec<NodeChirho<'_>>, CabalErrorChirho> {
    let mut lines_chirho = Vec::new();
    for (index_chirho, raw_chirho) in text_chirho.lines().enumerate() {
        let number_chirho = u32::try_from(index_chirho + 1)
            .map_err(|_| error_chirho(u32::MAX, "the file has too many lines"))?;
        let unindented_chirho = raw_chirho.trim_start_matches(' ');
        let content_chirho = unindented_chirho.trim_end();
        if content_chirho.is_empty() || content_chirho.starts_with("--") {
            continue;
        }
        if raw_chirho.contains('\t') {
            return Err(error_chirho(
                number_chirho,
                "a tab character: its width in the layout is not defined here",
            ));
        }
        lines_chirho.push(LineChirho {
            number_chirho,
            indent_chirho: raw_chirho.len() - unindented_chirho.len(),
            text_chirho: content_chirho,
        });
    }
    let mut position_chirho = 0;
    block_chirho(&lines_chirho, &mut position_chirho, 0)
}
