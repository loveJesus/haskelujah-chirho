// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! The text of a source file as GHC's `hGetStringBuffer` and `nextChar` have it.
//! workflow: next-pipeline-chirho/front-end-chirho/parse-chirho (reading characters)

/// The characters of a source file, without a byte order mark. A byte that is no part of a
/// UTF-8 character becomes a NUL, which the lexer takes in comments and quasi-quotes and
/// refuses everywhere else.
pub fn decode_source_chirho(bytes_chirho: &[u8]) -> String {
    let bytes_chirho = bytes_chirho
        .strip_prefix("\u{FEFF}".as_bytes())
        .unwrap_or(bytes_chirho);
    let mut text_chirho = String::with_capacity(bytes_chirho.len());
    for chunk_chirho in bytes_chirho.utf8_chunks() {
        text_chirho.push_str(chunk_chirho.valid());
        text_chirho.extend(chunk_chirho.invalid().iter().map(|_| '\0'));
    }
    text_chirho
}
