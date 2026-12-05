<!-- For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV) -->

# Next: the C preprocessor in Rust

Crate `crates/haskelujah-cpp-chirho` (package `haskelujah-cpp`, no dependencies). It replaces the `clang -E` call GHC makes for a Haskell source that uses the CPP extension, so that building Haskell needs no C compiler.

GHC 9.14.1 on macOS runs `clang -E -undef -traditional -x assembler-with-cpp` with `-I`, `-D`, `-U` and `-include` words. The crate has two layers. `preprocess_chirho` follows clang 21's preprocessor for that dialect function by function and names the clang function each part comes from. `ghc_preprocess_chirho` puts in front of it what GHC's driver adds for a Haskell source. Both are measured against clang and against GHC, not against the C standard: what Haskell sources rely on is clang's actual behaviour, including that a `#` line which is no directive stays text, that whitespace is kept, and where line markers appear.

## What GHC's driver adds

`ghc_chirho.rs` is `doCpp`, `generatePackageVersionMacros` and `getGhcVersionIncludeFlags` of GHC's `compiler/GHC/SysTools/Cpp.hs`. Every input GHC takes from its flags and its package database is a field of `GhcCppChirho`, and none has a default: a macro that is left out reads as undefined, and `#ifdef` then takes the other branch without a word.

```mermaid
flowchart TD
  A["ghc_preprocess_chirho(main name, main text, GhcCppChirho)<br/>ghc_chirho.rs"] --> B["command_chirho: the words in doCpp's order"]
  B --> B1["The user's words first: -include, -D, -U, -I.<br/>Any other word is refused"]
  B1 --> B2["The build and the target platform:<br/>-Ddarwin_BUILD_OS -Daarch64_BUILD_ARCH -Ddarwin_HOST_OS -Daarch64_HOST_ARCH"]
  B2 --> B3["-D__GLASGOW_HASKELL_TH__, then<br/>-D__GLASGOW_HASKELL_ASSERTS_IGNORED__ when assertions are ignored"]
  B3 --> B4["-U__PIC__ -D__PIC__, the instruction-set macros,<br/>the I/O manager macros"]
  B4 --> C["Forced includes: the user's, ghcversion.h,<br/>then the package version macros"]
  C --> D["package_version_macros_chirho: VERSION_x and MIN_VERSION_x<br/>for each package the source sees"]
  D --> E["WithPackageMacrosChirho: that text is answered from memory under its name;<br/>every other file goes through SearchPathChirho"]
  E --> F["preprocess_chirho"]
```

GHC ignores assertions under `-fignore-asserts`, which `-O` turns on and a source can set in its own `OPTIONS_GHC`. The caller says which it is.

Not modelled: the directories GHC passes with `-iquote`. A caller that has any must refuse the run.

## One run

```mermaid
flowchart TD
  A["preprocess_chirho(main name, main text, config)<br/>lib.rs"] --> B["Check the command line; write the three texts clang reads before the main file:<br/>its own definitions, the -D and -U words, one #include per forced include"]
  B --> C["PreprocessorChirho: a stack of sources<br/>preprocessor_chirho.rs"]
  C --> D{"Top of the stack"}
  D -->|file| E["FileLexerChirho: bytes to tokens, whitespace and comments kept,<br/>clang's start-of-line flags<br/>lexer_chirho.rs, lexer_chirho/scan_chirho.rs"]
  D -->|macro expansion| F["TokenLexerChirho: the tokens of one expansion<br/>macro_chirho.rs"]
  E --> G{"Token"}
  F --> G
  G -->|"# at the start of a line"| H["handle_directive_chirho<br/>preprocessor_chirho/directive_chirho.rs"]
  G -->|"name of a macro"| I["expand_macro_chirho: arguments, substitution, rescan<br/>preprocessor_chirho/expand_chirho.rs"]
  G -->|"end of a file"| J["Leave the file; an open #if is an error"]
  G -->|"anything else"| K["PrinterChirho: text, spacing and line markers as clang -E prints them<br/>printer_chirho.rs"]
  H -->|"#if #ifdef #elif #else #endif"| L["Conditionals and skipping<br/>preprocessor_chirho/conditional_chirho.rs"]
  L --> M["#if expressions: 64-bit, signed and unsigned as clang computes them<br/>preprocessor_chirho/expression_chirho.rs"]
  H -->|"#include"| N["IncludeResolverChirho finds the file;<br/>a guarded or once-only file is not read twice"]
  N --> O["SearchPathChirho: the including file's directory, then the -I directories<br/>search_chirho.rs"]
  H -->|"#define #undef #line #pragma once"| C
  H -->|"not a directive"| K
  I --> C
  J --> C
  K --> P["Output: clang's whole output. The markers of the built-in and command-line texts,<br/>each forced include's own text between its markers, then the main file"]
```

A forced include can hold Haskell text as well as macros, and that text is part of the program, so nothing of the output is dropped. `ghc -E` writes one `{-# LINE 1 "file" #-}` line of its own in front of it.

Every token read, every byte of a file read and every byte written is counted against `LimitsChirho`, the text of clang's own definitions and tokens in skipped branches included. The bound on output holds for the whole output: it is looked at after every marker and every token, and once more with the final line end, so a run fits exactly when its whole output does, a main file with no text included. The bound on file bytes is a bound on the text a run accepts. A reader hands a file over whole before the run can count it, so a reader of files that are not in memory already has to bound its own reading; `DiskReaderChirho` does not, and serves the comparison tools only. `examples/preprocess_chirho.rs` is the GHC layer from a command line.

## How a run ends

A run gives the output or one error with a file, a line and a kind:

| Kind | Meaning |
| --- | --- |
| `SourceChirho` | clang reports an error for this input too. The file and line are clang's, following `#line` as its messages do. A fault in the command line is placed in `<command line>` or `<built-in>` at clang's line. |
| `UnsupportedChirho` | The input asks for something this crate does not do. clang may accept it. |
| `LimitChirho` | A bound was reached: one of the three budgets (2^26 each unless the caller sets them), or nesting deeper than 200 includes, 256 pending argument expansions or 256 levels of an `#if` expression. |
| `InternalChirho` | The crate's own bookkeeping failed. |

What is refused as unsupported, instead of printing text that could differ from clang's:

- a `##` inside the body of an object-like macro, where clang pastes, and variadic macros. A `##` at either end of such a body is clang's own error, and inside a function-like body it is plain text in this dialect and is kept;
- every `#pragma` but `once`; `#include_next`, `#import`, `#ident`, `#sccs`, `#embed`, `#__include_macros`; `__has_include`; an include whose name comes from a macro; a `#line` whose file name holds an escape;
- builtin macros other than `__LINE__`, `__FILE__`, `__COUNTER__` and `__INCLUDE_LEVEL__`;
- character constants and the `wb` suffix in `#if`;
- a universal character name inside an identifier or number; a NUL character;
- at the GHC layer, a user's word other than `-include`, `-D`, `-U` and `-I`.

`src/tests_chirho/errors_chirho.rs` holds one input for each, with clang's own verdict recorded beside it.

## How it is checked

```mermaid
flowchart LR
  A["fixtures-chirho/*/NAME.in<br/>(+ NAME.args, headers)"] -->|"regenerate_chirho.py: the local clang, GHC's flags"| B["NAME.expected: clang's whole output"]
  A --> C["fixtures_match_clang_chirho<br/>src/tests_chirho/fixtures_chirho.rs"]
  B --> C
  C -->|"byte for byte"| D["cargo test -p haskelujah-cpp"]
  E["The command ghc -E -v3 printed and the file of<br/>package macros -keep-tmp-files left"] --> F["command_is_ghcs_chirho, package_macros_are_ghcs_chirho<br/>src/tests_chirho/ghc_chirho.rs"]
  F --> D
  G["Inputs clang refuses, inputs refused here only,<br/>runaway inputs, small budgets"] --> H["src/tests_chirho/errors_chirho.rs"]
  H --> D
```

- **Fixtures.** 32 inputs in seven directories. `regenerate_chirho.py --check` shows whether another clang prints the same as the committed expectations, which Apple clang 21.0.0 (clang-2100.3.34.2) wrote. The `command-line-chirho` fixtures are run with no word from GHC at all: they show what a direct caller of `preprocess_chirho` sees, clang's own `__ASSEMBLER__` among it.
- **GHC's own inputs.** The words and the package macro text are compared with what GHC 9.14.1 printed and kept on 64-bit ARM macOS, the place of the assertion word included.
- **GHC on its own libraries.** The boot library crate compares whole outputs with `ghc -E` for every source of `ghc-internal`, `ghc-prim` and `base` that uses CPP, through the same GHC layer. On 2026-12-04 that was 111 runs, the control sources among them: 110 equal byte for byte, and one refused by both at the same line. See `boot-libraries-chirho.md`.

Not measured: other platforms, other clang versions, and `.hsc` files, which go through `hsc2hs` first.
