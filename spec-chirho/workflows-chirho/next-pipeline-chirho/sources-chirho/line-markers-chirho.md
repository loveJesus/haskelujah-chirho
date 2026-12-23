<!-- For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV) -->

# Line markers, literals at line ends, and `#` brackets

What GHC's lexer decides before any parsing, held against GHC 9.14.1's own answers.

```mermaid
flowchart TD
  source["Preprocessed source"] --> start{"Start of a line?"}
  start -->|"# 12 file, #line 12 file"| marker["One LineMarker token<br/>lex_line_start_chirho"]
  start -->|"#pragma, #!, space #!"| passed["A comment token"]
  source --> pragma["LINE pragma<br/>lex_line_pragma_chirho"] --> marker
  source --> block["Marker inside a comment or pragma<br/>marker_in_block_chirho"] --> table
  marker --> table["LineTableChirho: byte to file and line"]
  source --> literal["String or character literal<br/>lex_string_chirho, lex_char_chirho"]
  source --> hash["Brackets by the module's language<br/>BracketsChirho"]
  marker -->|"a form not read yet"| unread["Error token with a reason: Unsupported"]
  marker -->|"text no lexer reads"| wrong["Error token: wrong source"]
```

- The rules are GHC's `Lexer.x`, once, in `haskelujah-flags` (`line_marker_chirho`, `pragma_word_chirho`). The header reader and the lexer both use them.
- Bytes stay the bytes of the text that was lexed. What a marker says about files and lines is only in the table. The line after a marker is the marker's number.
- GHC reads a marker inside a block comment or a pragma too, and the marker takes the rest of its line, a `-}` included.
- After `where`, `let`, `do`, `of` or `if`, before the block's first token, every `#` in the first column starts a marker.
- Text the preprocessor has not run on (Next's facade and manifest readers) is lexed with `unpreprocessed_chirho`: a `#` there is a directive for the caller.
- A string holds no line end and no control character outside a gap. A literal that breaks off is an error to the end of its line.
- Under UnboxedTuples or UnboxedSums `(#` answers `#)` only. With neither, `(#` is a bracket and an operator, which the reused parser does not read, so it is Unsupported.

Reference tables: `crates/haskelujah-parser-chirho/reference-chirho/*.tsv`. `source_cases_chirho.py` asks GHC again. The tests name every case that is not read as GHC reads it, with the reason: comments and non-ASCII file names inside a marker, a comment that opens on a marker's line, multiline strings, and pragmas not checked yet.
