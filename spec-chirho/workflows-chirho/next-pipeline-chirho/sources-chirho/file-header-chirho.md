<!-- For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV) -->

# A source's header and its flags

Crate `crates/haskelujah-flags-chirho` (package `haskelujah-flags`, no dependencies).

A Haskell source says how it is compiled in the pragmas at its top: `LANGUAGE`,
`OPTIONS_GHC`, `OPTIONS_HADDOCK` and `INCLUDE`. GHC reads them before it does anything
else with the file, because they decide what happens next: whether the C preprocessor
runs, with which words, and which extensions the parser is set up with. This crate reads
those pragmas as GHC 9.14.1 does and applies the flags they carry.

The specification is GHC's own source: `getOptions'` and `toArgs` in
`compiler/GHC/Parser/Header.hs`, the lexer states `bol` and `option_prags` in
`compiler/GHC/Parser/Lexer.x`, and the flag table and `processArgs` in
`compiler/GHC/Driver/Session.hs` and `compiler/GHC/Driver/CmdLine.hs`.

## Reading a header

`header_options_chirho(text)` gives the option words of the header in the order GHC hands
them to its flag parser, each with the bytes of the source it was read from.

```mermaid
flowchart TD
    start["start of the text,<br/>behind one byte order mark"] --> bol
    bol["start of a line (bol_chirho)<br/>blank lines, # 12 &quot;file&quot; markers,<br/>#pragma lines, #! lines"] --> token
    token["next token (token_chirho)<br/>blank text and comments are skipped"] --> kind{what is it}
    kind -->|"LANGUAGE"| language["names separated by commas<br/>each must be a name GHC supports"]
    kind -->|"OPTIONS_GHC, OPTIONS"| options["words split at blank text"]
    kind -->|"OPTIONS_HADDOCK, INCLUDE"| text["flag and the pragma's text"]
    kind -->|"LINE, COLUMN"| token
    kind -->|"unknown pragma,<br/>another compiler's pragma"| token
    kind -->|"a line end"| bol
    kind -->|"anything else,<br/>or text the lexer cannot read"| done[the header ends]
    language --> words[option words]
    options --> words
    text --> words
    words --> token
```

What the header is, in GHC's terms:

- One byte order mark at the very start of a file is dropped before anything reads the
  file (`skipBOM` in `compiler/GHC/Data/StringBuffer.hs`). The place behind it is the
  start of a line, so a line marker or a script's `#!` line can stand there. Every place
  this crate gives still counts the mark's bytes: it is a place in the file as it is
  stored. `byte_order_mark_length_chirho` gives the mark's length to a caller that hands
  the text on to a parser. The same character anywhere else is text the lexer cannot
  read.
- The header ends, without a word of complaint, at the first token that is neither a
  comment nor one of the four pragmas. A pragma after that point is not part of the
  header. Text the lexer cannot read ends the header the same way, because the parser
  meets it again and reports it there.
- A `LANGUAGE` pragma that is not a list of names, a name GHC does not support, and an
  `OPTIONS_GHC` pragma whose words cannot be split are errors of the source.
- A pragma GHC does not know, and the pragmas of other compilers (`OPTIONS_HUGS` and its
  like), are comments. Declaration pragmas such as `INLINE` are tokens, so they end the
  header.
- Inside a block comment, a line that starts with `#` is first read as the start of a
  line. A line marker there takes the rest of its line with it, so a `-}` on that line
  does not close the comment.

## Applying flags

`SessionChirho` is the part of GHC's `DynFlags` that the stages built so far read.
`apply_command_line_chirho` applies the words of a command line and `apply_header_chirho`
the words of a header, in order. A later flag undoes an earlier one.

```mermaid
flowchart TD
    word[one word] --> flag{which flag}
    flag -->|"-cpp, -XCPP, -XNoCPP"| cpp[preprocess or not]
    flag -->|"-X and a supported name"| ext["name recorded<br/>Safe, Trustworthy, Unsafe must agree"]
    flag -->|"-O, -O2, -O0, -Onot,<br/>-fignore-asserts"| asserts[ignore assertions or not]
    flag -->|"-optP, -D, -U"| pp[word for the preprocessor]
    flag -->|"-I"| dir[include directory]
    flag -->|"-optc, -optcxx<br/>and their argument"| none
    flag -->|"-this-unit-id<br/>(command line only)"| unit[unit name]
    flag -->|"warning flags,<br/>five optimiser and interface flags"| none[no effect here]
    flag -->|"an error in GHC too"| source[SourceChirho]
    flag -->|"anything else"| refused[UnsupportedChirho]
```

The table holds the flags GHC's own libraries pass and their nearest relatives. Every
other word is refused, so a flag this compiler does not act on yet shows up as a named
blocker and is never passed over.

`-optc` and `-optcxx` hand one word to the C or the C++ compiler, which nothing here runs.
`hsc2hs` writes `{-# OPTIONS_GHC -optc-D<name> #-}` into the header of its output for a
`#define`, so a source that came from an `.hsc` file needs them read. Each takes its
argument attached, after `=`, or as the next word, whatever that word is. GHC takes the
longest flag a word starts with: `-optcxx` alone waits for its argument.

## How a reading ends

| Result | Meaning |
| --- | --- |
| words, or a session | The header was read as GHC reads it. |
| `SourceChirho` | GHC reports an error for this source too. |
| `UnsupportedChirho` | This crate does not read the construct or flag yet. GHC may accept it. |

Refused as not read yet:

- an `OPTIONS_GHC` pragma with a quoted word or in the list form `["-a", "-b"]`;
- a character outside ASCII in the few places where GHC's answer depends on its Unicode
  category: directly after the dashes of a possible line comment, directly after a known
  pragma name, beside a name in a `LANGUAGE` pragma, and in the file name of a line
  marker;
- a comment inside a `LINE` or `COLUMN` pragma or directly after a line marker's file name;
- `-Werror` and `-Werror=name`, an `@file` of more words, an optimisation level that is
  not written as a plain number, and every flag outside the table.

One consequence reaches past the header: the preprocessor's output starts with line
markers that carry the source's path, and that output's header is read too. A source
that uses CPP and lies under a path with a character outside ASCII is therefore refused
until GHC's table of Unicode categories is part of this crate. No embedded source has
such a path.

## How it is checked

```mermaid
flowchart LR
    cases["reference-chirho/header-cases-chirho/<br/>72 small sources"] --> script["header_cases_chirho.py<br/>runs ghc -E on each"]
    script --> answers["ghc-header-cases-9.14.1-chirho.txt<br/>cpp, plain or error"]
    answers --> test["cargo test -p haskelujah-flags"]
    cases --> test
    libs["every .hs and .hs-boot of<br/>ghc-internal, ghc-prim, base"] --> oracle["cargo test -p haskelujah-bootlib<br/>the header decides as GHC did"]
```

- GHC 9.14.1 was asked how it reads each of 72 header cases: it ran the preprocessor on
  37, ran none on 25 and stopped with an error on 10. Six are for the C compiler words. Fourteen of them have a byte order
  mark: at the start, twice at the start, and in later places. `header_cases_chirho.py` writes that
  answer to a kept file, and fails without `--write` when GHC says something else now.
  The Rust test needs no GHC: it requires the reader to agree with the kept file for
  every case, and every case on disk to have an answer.
- The flag orderings in the Rust tests are the ones GHC 9.14.1 was run with: which
  optimisation flags leave assertions ignored, the order of preprocessor words, and
  which command lines it stops at.
- The list of extension names is the output of `ghc --supported-extensions` on 64-bit
  ARM macOS, kept unchanged so that `diff` against a newer GHC shows what moved. GHC
  makes the list for its target: the JavaScript and WebAssembly targets have
  `JavaScriptFFI` in addition, and AIX lacks `TemplateHaskell` and `QuasiQuotes`.
- The boot library crate reads the header of every embedded source and requires the
  decision GHC made for it: 552 sources and 10 control runs on 2026-12-04. See
  `boot-libraries-chirho.md`.
