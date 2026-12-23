// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Which file and line a byte of a text came from, as the text's line markers say. The
//! bytes themselves are never renumbered: a token's place is its offset in the text that
//! was lexed, and this table is asked only when a place has to be shown to a person.
//! workflow: next-pipeline-chirho/sources-chirho/line-markers-chirho

use super::MarkerChirho;

/// One marker's say: from `from_chirho` on, the text is `file_chirho`, and the line after
/// the marker's own is `line_chirho`.
#[derive(Debug, Clone, PartialEq, Eq)]
struct OriginChirho {
    /// The byte after the marker.
    from_chirho: usize,
    /// Which line of the text the marker ends on, counted from zero.
    own_line_chirho: usize,
    line_chirho: u64,
    file_chirho: String,
}

/// The line markers of one text, ready to be asked about a byte.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LineTableChirho {
    /// The byte each line of the text starts at.
    line_starts_chirho: Vec<usize>,
    origins_chirho: Vec<OriginChirho>,
}

impl LineTableChirho {
    /// The table of a text and the markers its lexer met, in the order of the text
    /// (`LexerChirho::markers_chirho` after the whole text was lexed).
    pub fn new_chirho(source_chirho: &str, markers_chirho: &[MarkerChirho]) -> Self {
        let line_starts_chirho: Vec<usize> = std::iter::once(0)
            .chain(
                source_chirho
                    .bytes()
                    .enumerate()
                    .filter(|(_, byte_chirho)| *byte_chirho == b'\n')
                    .map(|(at_chirho, _)| at_chirho + 1),
            )
            .collect();
        let mut table_chirho = Self {
            line_starts_chirho,
            origins_chirho: Vec::new(),
        };
        for marker_chirho in markers_chirho {
            let origin_chirho = OriginChirho {
                from_chirho: marker_chirho.end_chirho,
                own_line_chirho: table_chirho.own_line_chirho(marker_chirho.end_chirho),
                // A number too large to count with stays as large as can be counted.
                line_chirho: marker_chirho.line_chirho(source_chirho).unwrap_or(u64::MAX),
                file_chirho: marker_chirho.file_chirho(source_chirho),
            };
            table_chirho.origins_chirho.push(origin_chirho);
        }
        table_chirho
    }

    /// Which line of the text itself a byte is on, counted from zero. A table of no text
    /// has the one line.
    fn own_line_chirho(&self, offset_chirho: usize) -> usize {
        self.line_starts_chirho
            .partition_point(|start_chirho| *start_chirho <= offset_chirho)
            .saturating_sub(1)
    }

    /// The file and line GHC reports for a byte of the text. No file: no marker stands
    /// before the byte, and the line is a line of the text under its own name.
    ///
    /// A marker numbers the line after its own, so text behind a `LINE` pragma on the
    /// pragma's line is one line before that.
    pub fn place_chirho(&self, offset_chirho: usize) -> (Option<&str>, u64) {
        let own_line_chirho = self.own_line_chirho(offset_chirho);
        let before_chirho = self
            .origins_chirho
            .partition_point(|origin_chirho| origin_chirho.from_chirho <= offset_chirho);
        let Some(origin_chirho) = before_chirho
            .checked_sub(1)
            .map(|index_chirho| &self.origins_chirho[index_chirho])
        else {
            return (None, own_line_chirho as u64 + 1);
        };
        let lines_on_chirho = (own_line_chirho - origin_chirho.own_line_chirho) as u64;
        let line_chirho = origin_chirho
            .line_chirho
            .saturating_add(lines_on_chirho)
            .saturating_sub(1);
        (Some(&origin_chirho.file_chirho), line_chirho)
    }
}
