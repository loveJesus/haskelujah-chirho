<!-- For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV) -->

# Next: the C preprocessor in Rust

Crate `crates/haskelujah-cpp-chirho` (package `haskelujah-cpp`, no dependencies). It replaces the `clang -E` call GHC makes for a Haskell source that uses the CPP extension, so that building Haskell needs no C compiler.

GHC 9.14.1 on macOS runs `clang -E -undef -traditional -x assembler-with-cpp` with `-I`, `-D` and `-include` words. The crate follows clang 21's preprocessor for that dialect function by function and names the clang function each part comes from. It is measured against clang and against GHC, not against the C standard: what Haskell sources rely on is clang's actual behaviour, including that a `#` line which is no directive stays text, that whitespace is kept, and where line markers appear.

## One run

```mermaid
flowchart TD
  A["preprocess_chirho(main name, main text, config)<br/>lib.rs"] --> B["Check the command line; write the predefines buffer:<br/>one #define per definition, one #include per forced include"]
  B --> C["PreprocessorChirho: a stack of sources<br/>preprocessor_chirho.rs"]
  C --> D{"Top of the stack"}
  D -->|file| E["FileLexerChirho: bytes to tokens, whitespace and comments kept,<br/>clang's start-of-line flags<br/>lexer_chirho.rs, lexer_chirho/scan_chirho.rs"]
  D -->|macro expansion| F["TokenLexerChirho: the tokens of one expansion<br/>macro_chirho.rs"]
  E --> G{"Token"}
  F --> G
  G -->|"# at the start of a line"| H["handle_directive_chirho<br/>directive_chirho.rs"]
  G -->|"name of a macro"| I["expand_macro_chirho: arguments, substitution, rescan<br/>expand_chirho.rs"]
  G -->|"end of a file"| J["Leave the file; an open #if is an error"]
  G -->|"anything else"| K["PrinterChirho: text, spacing and line markers as clang -E prints them<br/>printer_chirho.rs"]
  H -->|"#if #ifdef #elif #else #endif"| L["Conditionals and skipping<br/>conditional_chirho.rs"]
  L --> M["#if expressions: 64-bit, signed and unsigned as clang computes them<br/>expression_chirho.rs"]
  H -->|"#include"| N["IncludeResolverChirho finds the file;<br/>a guarded or once-only file is not read twice"]
  N --> O["SearchPathChirho: the including file's directory, then the -I directories<br/>search_chirho.rs"]
  H -->|"#define #undef #line #pragma once"| C
  H -->|"not a directive"| K
  I --> C
  J --> C
  K --> P["Output: # 1 &quot;main&quot;, then the main file's text"]
```

Nothing is printed until the predefines buffer ends, so the output starts at the main file. `examples/preprocess_chirho.rs` is the same run from a command line.

## What is refused

Anything clang reports as an error ends the run with an error that names the file and the line, following `#line` as clang's messages do. The crate also refuses what it does not do, instead of printing text that could differ from clang's:

- `##` and variadic macros;
- every `#pragma` but `once`; `#include_next`, `#import`, `#ident`, `#sccs`, `#embed`; an include named by a macro;
- builtin macros other than `__LINE__`, `__FILE__`, `__COUNTER__` and `__INCLUDE_LEVEL__`;
- character constants and the `wb` suffix in `#if`;
- a universal character name inside an identifier or number; a NUL character;
- nesting deeper than 200 includes, 256 pending argument expansions or 256 levels of an `#if` expression.

`src/tests_chirho/errors_chirho.rs` holds one input for each, with clang's own verdict recorded beside it.

## How it is checked

```mermaid
flowchart LR
  A["fixtures-chirho/*/NAME.in<br/>(+ NAME.args)"] -->|"regenerate_chirho.py: the local clang, GHC's flags"| B["NAME.expected"]
  A --> C["fixtures_match_clang_chirho<br/>src/tests_chirho/fixtures_chirho.rs"]
  B --> C
  C -->|"byte for byte"| D["cargo test -p haskelujah-cpp"]
  E["GHC 9.14.1 source tree:<br/>libraries/ghc-internal, libraries/base"] -->|"ghc -E -v3 per module"| F["GHC's output and the clang command it ran"]
  E -->|"preprocess_chirho, same directory, same options"| G["Our output"]
  F --> H["reference-chirho/compare_ghc_chirho.py"]
  G --> H
  H -->|"equal, refused by both, different, skipped"| I["Summary; hash manifest when nothing differs"]
```

- **Fixtures.** `regenerate_chirho.py --check` shows whether another clang prints the same as the committed expectations, which Apple clang 21.0.0 (clang-2100.3.34.2) wrote.
- **GHC's libraries.** `compare_ghc_chirho.py` needs GHC 9.14.1 and its source tree. Measured 2026-12-04 on aarch64 macOS: 527 modules, 100 use CPP: 99 equal output, 1 refused by both at the same line (`GHC/Internal/Bignum/Backend/Check.hs`, which the native bignum configuration does not build); 1 skipped because GHC rejects it before preprocessing (`GHC/Internal/JS/Prim.hs`). The file of package version macros that GHC writes for each run was left out on our side, so none of the 99 depends on it.
- **Manifest.** `reference-chirho/ghc-9.14.1-aarch64-darwin-chirho.sha256` holds the SHA-256 of each equal output with line-marker paths cut down to file names. It is for a test that needs no GHC, once the library sources are embedded.

Not measured: other platforms, other clang versions, and `.hsc` files, which go through `hsc2hs` first.
