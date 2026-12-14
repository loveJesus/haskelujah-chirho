// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! hsc2hs's reader of a `.hsc` file: `HSCParser.hs` of the hsc2hs that GHC 9.14.1 ships
//! (`utils/hsc2hs`). The file becomes Haskell text and special forms. A special starts at
//! a `#` that stands alone as a run of Haskell symbol characters, and is `#key argument`
//! to the end of the line or `#{key argument}`.
//!
//! The text is what hsc2hs writes back: `##` in a run of symbol characters is one `#`,
//! and a special's argument leaves out each backslash that continues its line, with that
//! line break. Positions count as hsc2hs counts: from line 1 and column 1, one column per
//! character, and `LINE` and `COLUMN` pragmas in the text move them.
//! workflow: next-pipeline-chirho/sources-chirho/hsc2hs-chirho

/// How deep brackets may nest in one argument. hsc2hs reads them by recursion without a
/// bound; this bound keeps a hostile file from exhausting the stack.
const MAX_NESTING_CHIRHO: usize = 256;

/// Where a token starts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PositionChirho {
    /// The file name: the one the reader was given, or the last `LINE` pragma's.
    pub(crate) name_chirho: String,
    /// Can be zero or less after a `LINE` pragma with a small number, as in hsc2hs.
    pub(crate) line_chirho: i64,
    pub(crate) column_chirho: i64,
}

/// One piece of a `.hsc` file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum TokenChirho {
    /// Haskell text as hsc2hs writes it back.
    TextChirho {
        position_chirho: PositionChirho,
        text_chirho: String,
    },
    /// A special form. The position is that of its key.
    SpecialChirho {
        position_chirho: PositionChirho,
        key_chirho: String,
        argument_chirho: String,
    },
}

/// Why a file could not be read. hsc2hs stops with `name:line: message` for every fault
/// but a limit, which is this crate's own.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ReadFaultChirho {
    pub(crate) position_chirho: PositionChirho,
    pub(crate) message_chirho: String,
    /// A bound of this reader was reached, or a number was too large for it: hsc2hs may
    /// read such a file.
    pub(crate) beyond_reader_chirho: bool,
}

/// GHC's `isSpace` on the characters of a file, which are bytes: the ASCII white space and
/// the no-break space.
pub(crate) fn is_space_chirho(character_chirho: char) -> bool {
    character_chirho == ' '
        || ('\t'..='\r').contains(&character_chirho)
        || character_chirho == '\u{a0}'
}

/// GHC's `isAlpha`. On characters up to U+00FF, which are all a file's characters can
/// be, Unicode's Alphabetic property and GHC's letter categories pick the same ones.
fn is_alpha_chirho(character_chirho: char) -> bool {
    character_chirho.is_alphabetic()
}

/// GHC's `isAlphaNum`, which agrees in the same way.
fn is_alpha_num_chirho(character_chirho: char) -> bool {
    character_chirho.is_alphanumeric()
}

/// hsc2hs's `isHsSymbol`.
fn is_symbol_chirho(character_chirho: char) -> bool {
    "!#$%&*+./<=>?@\\^|-~".contains(character_chirho)
}

/// The rest of a Haskell name, a quote included.
fn is_name_rest_chirho(character_chirho: char) -> bool {
    is_alpha_num_chirho(character_chirho) || character_chirho == '_' || character_chirho == '\''
}

/// hsc2hs's `unescapeHashes`: each `##` read from the left is one `#`.
fn unescape_hashes_chirho(symbols_chirho: &str) -> String {
    symbols_chirho.replace("##", "#")
}

#[derive(Clone)]
struct CursorChirho {
    index_chirho: usize,
    position_chirho: PositionChirho,
}

struct ReaderChirho<'a> {
    characters_chirho: &'a [char],
    cursor_chirho: CursorChirho,
}

impl ReaderChirho<'_> {
    fn peek_chirho(&self, offset_chirho: usize) -> Option<char> {
        self.characters_chirho
            .get(self.cursor_chirho.index_chirho + offset_chirho)
            .copied()
    }

    /// Takes one character and moves the position as `updatePos` does. Only called when
    /// a character is there.
    fn bump_chirho(&mut self) -> char {
        let character_chirho = self.characters_chirho[self.cursor_chirho.index_chirho];
        self.cursor_chirho.index_chirho += 1;
        let position_chirho = &mut self.cursor_chirho.position_chirho;
        if character_chirho == '\n' {
            position_chirho.line_chirho += 1;
            position_chirho.column_chirho = 1;
        } else {
            position_chirho.column_chirho += 1;
        }
        character_chirho
    }

    /// `lookAheadC`: the character `offset_chirho` places on, with every backslash that
    /// ends a line left out together with the line break.
    fn peek_joined_chirho(&self, offset_chirho: usize) -> Option<char> {
        let mut index_chirho = self.cursor_chirho.index_chirho;
        let mut left_chirho = offset_chirho;
        loop {
            let character_chirho = *self.characters_chirho.get(index_chirho)?;
            if character_chirho == '\\'
                && self.characters_chirho.get(index_chirho + 1) == Some(&'\n')
            {
                index_chirho += 2;
            } else if left_chirho == 0 {
                return Some(character_chirho);
            } else {
                left_chirho -= 1;
                index_chirho += 1;
            }
        }
    }

    fn skip_continuations_chirho(&mut self) {
        while self.peek_chirho(0) == Some('\\') && self.peek_chirho(1) == Some('\n') {
            self.bump_chirho();
            self.bump_chirho();
        }
    }

    /// `satisfyC` once its test has passed: continued lines are skipped, then one
    /// character is taken.
    fn bump_joined_chirho(&mut self) -> char {
        self.skip_continuations_chirho();
        self.bump_chirho()
    }

    fn fault_chirho(&self, message_chirho: &str) -> ReadFaultChirho {
        ReadFaultChirho {
            position_chirho: self.cursor_chirho.position_chirho.clone(),
            message_chirho: message_chirho.to_owned(),
            beyond_reader_chirho: false,
        }
    }

    /// Takes characters while `test_chirho` holds and says how many.
    fn take_while_chirho(
        &mut self,
        test_chirho: impl Fn(char) -> bool,
        output_chirho: &mut String,
    ) -> usize {
        let mut count_chirho = 0;
        while self.peek_chirho(0).is_some_and(&test_chirho) {
            output_chirho.push(self.bump_chirho());
            count_chirho += 1;
        }
        count_chirho
    }

    fn take_if_chirho(
        &mut self,
        test_chirho: impl Fn(char) -> bool,
        output_chirho: &mut String,
    ) -> Option<()> {
        self.peek_chirho(0)
            .filter(|character_chirho| test_chirho(*character_chirho))?;
        output_chirho.push(self.bump_chirho());
        Some(())
    }

    /// hsc2hs's `text`: Haskell text up to a `#` that stands alone, which is taken and not
    /// written, or to the end of the file.
    fn text_chirho(&mut self, output_chirho: &mut String) -> Result<(), ReadFaultChirho> {
        while let Some(first_chirho) = self.peek_chirho(0) {
            if is_alpha_chirho(first_chirho) || first_chirho == '_' {
                output_chirho.push(self.bump_chirho());
                self.take_while_chirho(is_name_rest_chirho, output_chirho);
            } else if is_symbol_chirho(first_chirho) {
                let mut symbols_chirho = String::new();
                self.take_while_chirho(is_symbol_chirho, &mut symbols_chirho);
                if symbols_chirho == "#" {
                    return Ok(());
                }
                if symbols_chirho.len() >= 2
                    && symbols_chirho
                        .chars()
                        .all(|character_chirho| character_chirho == '-')
                {
                    // A line comment: nothing in it is special.
                    output_chirho.push_str(&symbols_chirho);
                    self.take_while_chirho(
                        |character_chirho| character_chirho != '\n',
                        output_chirho,
                    );
                } else {
                    output_chirho.push_str(&unescape_hashes_chirho(&symbols_chirho));
                }
            } else if first_chirho == '"' {
                output_chirho.push(self.bump_chirho());
                self.haskell_string_chirho('"', output_chirho);
            } else if first_chirho == '\'' {
                self.quote_chirho(output_chirho);
            } else if first_chirho == '{' && self.peek_chirho(1) == Some('-') {
                output_chirho.push(self.bump_chirho());
                output_chirho.push(self.bump_chirho());
                if !self.line_pragma_chirho(output_chirho)?
                    && !self.column_pragma_chirho(output_chirho)?
                {
                    self.haskell_comment_chirho(output_chirho);
                }
            } else {
                output_chirho.push(self.bump_chirho());
            }
        }
        Ok(())
    }

    /// The four cases of a single quote in `text` (hsc2hs's Note [Single Quotes]): an
    /// escaped character, a plain character, then a promoted name with a space before it,
    /// then any other promoted name.
    fn quote_chirho(&mut self, output_chirho: &mut String) {
        match (self.peek_chirho(1), self.peek_chirho(2)) {
            (Some('\\'), _) => {
                output_chirho.push(self.bump_chirho());
                self.haskell_string_chirho('\'', output_chirho);
            }
            (Some(_), Some('\'')) => {
                for _ in 0..3 {
                    output_chirho.push(self.bump_chirho());
                }
            }
            (Some(second_chirho), _) if is_space_chirho(second_chirho) => {
                output_chirho.push(self.bump_chirho());
                output_chirho.push(self.bump_chirho());
                self.take_while_chirho(is_space_chirho, output_chirho);
                self.take_while_chirho(is_name_rest_chirho, output_chirho);
            }
            _ => {
                output_chirho.push(self.bump_chirho());
                self.take_while_chirho(is_name_rest_chirho, output_chirho);
            }
        }
    }

    /// `hsString`: the rest of a literal up to its closing quote or the end of the file. A
    /// backslash before white space opens a gap, which ends at the next backslash.
    fn haskell_string_chirho(&mut self, quote_chirho: char, output_chirho: &mut String) {
        while let Some(character_chirho) = self.peek_chirho(0) {
            if character_chirho == quote_chirho {
                output_chirho.push(self.bump_chirho());
                return;
            }
            match (character_chirho, self.peek_chirho(1)) {
                ('\\', Some(next_chirho)) if is_space_chirho(next_chirho) => {
                    output_chirho.push(self.bump_chirho());
                    self.take_while_chirho(is_space_chirho, output_chirho);
                    let _ = self.take_if_chirho(|close_chirho| close_chirho == '\\', output_chirho);
                }
                ('\\', Some(_)) => {
                    output_chirho.push(self.bump_chirho());
                    output_chirho.push(self.bump_chirho());
                }
                _ => output_chirho.push(self.bump_chirho()),
            }
        }
    }

    /// `hsComment` after its opening `{-`: nested comments, to the matching `-}` or the end.
    fn haskell_comment_chirho(&mut self, output_chirho: &mut String) {
        let mut depth_chirho = 1_usize;
        while let Some(character_chirho) = self.peek_chirho(0) {
            match (character_chirho, self.peek_chirho(1)) {
                ('-', Some('}')) => {
                    output_chirho.push(self.bump_chirho());
                    output_chirho.push(self.bump_chirho());
                    depth_chirho -= 1;
                    if depth_chirho == 0 {
                        return;
                    }
                }
                ('{', Some('-')) => {
                    output_chirho.push(self.bump_chirho());
                    output_chirho.push(self.bump_chirho());
                    depth_chirho += 1;
                }
                _ => output_chirho.push(self.bump_chirho()),
            }
        }
    }

    /// The start shared by `linePragma` and `columnPragma`: `#`, white space, the word in
    /// either case, at least one white space character and at least one digit.
    fn pragma_number_chirho(
        &mut self,
        word_chirho: &str,
        text_chirho: &mut String,
    ) -> Option<String> {
        self.take_if_chirho(|character_chirho| character_chirho == '#', text_chirho)?;
        self.take_while_chirho(is_space_chirho, text_chirho);
        for expected_chirho in word_chirho.chars() {
            self.take_if_chirho(
                |character_chirho| character_chirho.eq_ignore_ascii_case(&expected_chirho),
                text_chirho,
            )?;
        }
        if self.take_while_chirho(is_space_chirho, text_chirho) == 0 {
            return None;
        }
        let mut digits_chirho = String::new();
        if self.take_while_chirho(
            |character_chirho| character_chirho.is_ascii_digit(),
            &mut digits_chirho,
        ) == 0
        {
            return None;
        }
        text_chirho.push_str(&digits_chirho);
        Some(digits_chirho)
    }

    fn pragma_end_chirho(&mut self, text_chirho: &mut String) -> Option<()> {
        for expected_chirho in ['#', '-', '}'] {
            self.take_if_chirho(
                |character_chirho| character_chirho == expected_chirho,
                text_chirho,
            )?;
        }
        Some(())
    }

    fn number_chirho(&self, digits_chirho: &str) -> Result<i64, ReadFaultChirho> {
        digits_chirho.parse().map_err(|_| ReadFaultChirho {
            beyond_reader_chirho: true,
            ..self.fault_chirho("a pragma's number is too large for this reader")
        })
    }

    /// `linePragma` right after `{-`. On a match the pragma is written as text and the next
    /// line is its number in its file; otherwise nothing is taken.
    fn line_pragma_chirho(&mut self, output_chirho: &mut String) -> Result<bool, ReadFaultChirho> {
        let start_chirho = self.cursor_chirho.clone();
        let mut text_chirho = String::new();
        let matched_chirho = (|| {
            let digits_chirho = self.pragma_number_chirho("LINE", &mut text_chirho)?;
            if self.take_while_chirho(is_space_chirho, &mut text_chirho) == 0 {
                return None;
            }
            self.take_if_chirho(|character_chirho| character_chirho == '"', &mut text_chirho)?;
            let mut name_chirho = String::new();
            self.take_while_chirho(|character_chirho| character_chirho != '"', &mut name_chirho);
            text_chirho.push_str(&name_chirho);
            self.take_if_chirho(|character_chirho| character_chirho == '"', &mut text_chirho)?;
            self.take_while_chirho(is_space_chirho, &mut text_chirho);
            self.pragma_end_chirho(&mut text_chirho)?;
            Some((digits_chirho, name_chirho))
        })();
        let Some((digits_chirho, name_chirho)) = matched_chirho else {
            self.cursor_chirho = start_chirho;
            return Ok(false);
        };
        let line_chirho = self.number_chirho(&digits_chirho)?;
        output_chirho.push_str(&text_chirho);
        self.cursor_chirho.position_chirho = PositionChirho {
            name_chirho,
            line_chirho: line_chirho - 1,
            column_chirho: 1,
        };
        Ok(true)
    }

    /// `columnPragma` right after `{-`, as [`Self::line_pragma_chirho`] with a column.
    fn column_pragma_chirho(
        &mut self,
        output_chirho: &mut String,
    ) -> Result<bool, ReadFaultChirho> {
        let start_chirho = self.cursor_chirho.clone();
        let mut text_chirho = String::new();
        let matched_chirho = (|| {
            let digits_chirho = self.pragma_number_chirho("COLUMN", &mut text_chirho)?;
            self.take_while_chirho(is_space_chirho, &mut text_chirho);
            self.pragma_end_chirho(&mut text_chirho)?;
            Some(digits_chirho)
        })();
        let Some(digits_chirho) = matched_chirho else {
            self.cursor_chirho = start_chirho;
            return Ok(false);
        };
        let column_chirho = self.number_chirho(&digits_chirho)?;
        output_chirho.push_str(&text_chirho);
        self.cursor_chirho.position_chirho.column_chirho = column_chirho;
        Ok(true)
    }

    /// `special`, after the `#` that starts it.
    fn special_chirho(&mut self) -> Result<TokenChirho, ReadFaultChirho> {
        while self.peek_joined_chirho(0).is_some_and(|character_chirho| {
            is_space_chirho(character_chirho) && character_chirho != '\n'
        }) {
            self.bump_joined_chirho();
        }
        if self.peek_joined_chirho(0) != Some('{') {
            return self.key_argument_chirho(false);
        }
        self.bump_joined_chirho();
        while self.peek_joined_chirho(0).is_some_and(is_space_chirho) {
            self.bump_joined_chirho();
        }
        let token_chirho = self.key_argument_chirho(true)?;
        self.expect_joined_chirho('}')?;
        Ok(token_chirho)
    }

    /// `charC_`: the character, after any continued lines, or the fault hsc2hs gives.
    fn expect_joined_chirho(&mut self, expected_chirho: char) -> Result<(), ReadFaultChirho> {
        self.skip_continuations_chirho();
        if self.peek_chirho(0) != Some(expected_chirho) {
            return Err(self.fault_chirho(&format!("'{expected_chirho}' expected")));
        }
        self.bump_chirho();
        Ok(())
    }

    /// `keyArg`: the key, the white space after it, and the argument. In braces a line
    /// break belongs to the argument; otherwise it ends it.
    fn key_argument_chirho(&mut self, braced_chirho: bool) -> Result<TokenChirho, ReadFaultChirho> {
        let position_chirho = self.cursor_chirho.position_chirho.clone();
        let mut key_chirho = String::new();
        match self.peek_joined_chirho(0) {
            Some(first_chirho) if is_alpha_chirho(first_chirho) || first_chirho == '_' => {
                key_chirho.push(self.bump_joined_chirho());
            }
            _ => {
                self.skip_continuations_chirho();
                return Err(self.fault_chirho("hsc keyword or '{' expected"));
            }
        }
        while self.peek_joined_chirho(0).is_some_and(|character_chirho| {
            is_alpha_num_chirho(character_chirho) || character_chirho == '_'
        }) {
            key_chirho.push(self.bump_joined_chirho());
        }
        while self.peek_joined_chirho(0).is_some_and(|character_chirho| {
            (is_space_chirho(character_chirho) && character_chirho != '\n')
                || (braced_chirho && character_chirho == '\n')
        }) {
            self.bump_joined_chirho();
        }
        let mut argument_chirho = String::new();
        self.argument_chirho(braced_chirho, &mut argument_chirho, 0)?;
        Ok(TokenChirho::SpecialChirho {
            position_chirho,
            key_chirho,
            argument_chirho,
        })
    }

    /// `argument`: C text up to a line break that ends it, or a closing bracket of an
    /// enclosing pair. Literals, comments and bracketed text are taken whole.
    fn argument_chirho(
        &mut self,
        line_break_inside_chirho: bool,
        output_chirho: &mut String,
        depth_chirho: usize,
    ) -> Result<(), ReadFaultChirho> {
        while let Some(first_chirho) = self.peek_joined_chirho(0) {
            match first_chirho {
                '\n' if line_break_inside_chirho => output_chirho.push(self.bump_joined_chirho()),
                '\n' | ')' | ']' | '}' => return Ok(()),
                '"' | '\'' => {
                    output_chirho.push(self.bump_joined_chirho());
                    self.c_literal_chirho(first_chirho, output_chirho);
                }
                '(' | '[' | '{' => {
                    if depth_chirho >= MAX_NESTING_CHIRHO {
                        return Err(ReadFaultChirho {
                            beyond_reader_chirho: true,
                            ..self.fault_chirho("brackets nest deeper than this reader follows")
                        });
                    }
                    output_chirho.push(self.bump_joined_chirho());
                    self.argument_chirho(true, output_chirho, depth_chirho + 1)?;
                    let close_chirho = match first_chirho {
                        '(' => ')',
                        '[' => ']',
                        _ => '}',
                    };
                    self.expect_joined_chirho(close_chirho)?;
                    output_chirho.push(close_chirho);
                }
                '/' if self.peek_joined_chirho(1) == Some('*') => {
                    output_chirho.push(self.bump_joined_chirho());
                    output_chirho.push(self.bump_joined_chirho());
                    while let Some(character_chirho) = self.peek_joined_chirho(0) {
                        let end_chirho =
                            character_chirho == '*' && self.peek_joined_chirho(1) == Some('/');
                        output_chirho.push(self.bump_joined_chirho());
                        if end_chirho {
                            output_chirho.push(self.bump_joined_chirho());
                            break;
                        }
                    }
                }
                '/' if self.peek_joined_chirho(1) == Some('/') => {
                    while self
                        .peek_joined_chirho(0)
                        .is_some_and(|character_chirho| character_chirho != '\n')
                    {
                        output_chirho.push(self.bump_joined_chirho());
                    }
                }
                _ => output_chirho.push(self.bump_joined_chirho()),
            }
        }
        Ok(())
    }

    /// `cString`: the rest of a C literal; a backslash takes the character after it.
    fn c_literal_chirho(&mut self, quote_chirho: char, output_chirho: &mut String) {
        while let Some(character_chirho) = self.peek_joined_chirho(0) {
            output_chirho.push(self.bump_joined_chirho());
            if character_chirho == quote_chirho {
                return;
            }
            if character_chirho == '\\' && self.peek_joined_chirho(0).is_some() {
                output_chirho.push(self.bump_joined_chirho());
            }
        }
    }
}

/// hsc2hs's `parser` over a whole file. `name_chirho` is the name the file was given by,
/// which positions start with.
///
/// hsc2hs reads the file's bytes, each byte one character, and drops every carriage
/// return first (`parseFile` in `Main.hs`); so does this, and every text it gives holds
/// one character per byte. A file of UTF-8 stays UTF-8 when those characters are written
/// back as bytes, since every cut is at an ASCII character.
// workflow: next-pipeline-chirho/sources-chirho/hsc2hs-chirho (reading the file)
pub(crate) fn tokens_chirho(
    name_chirho: &str,
    text_chirho: &str,
) -> Result<Vec<TokenChirho>, ReadFaultChirho> {
    let characters_chirho: Vec<char> = text_chirho
        .bytes()
        .filter(|byte_chirho| *byte_chirho != b'\r')
        .map(char::from)
        .collect();
    let mut reader_chirho = ReaderChirho {
        characters_chirho: &characters_chirho,
        cursor_chirho: CursorChirho {
            index_chirho: 0,
            position_chirho: PositionChirho {
                name_chirho: name_chirho.to_owned(),
                line_chirho: 1,
                column_chirho: 1,
            },
        },
    };
    let mut tokens_chirho = Vec::new();
    loop {
        let position_chirho = reader_chirho.cursor_chirho.position_chirho.clone();
        let mut output_chirho = String::new();
        reader_chirho.text_chirho(&mut output_chirho)?;
        if !output_chirho.is_empty() {
            tokens_chirho.push(TokenChirho::TextChirho {
                position_chirho,
                text_chirho: output_chirho,
            });
        }
        // A `#` that ends the file starts nothing.
        if reader_chirho.peek_chirho(0).is_none() {
            return Ok(tokens_chirho);
        }
        tokens_chirho.push(reader_chirho.special_chirho()?);
    }
}
