<!-- For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV) -->

# Next: from a source file to GHC's syntax tree

`crates/haskelujah-parser-chirho/src/ghc_chirho/` is GHC 9.14.1's own parser in Rust: its lexer with the layout algorithm, its grammar, and the code between the grammar and the tree. The tree is `crates/haskelujah-syntax-chirho/src/hs_chirho/`, the set of extensions `crates/haskelujah-flags-chirho/src/extension_chirho.rs`. GHC's names are kept, with our suffix, and each file names the GHC file it is from.

| Files | From GHC | What it is |
|---|---|---|
| `source_chirho`, `character_chirho` | `Utils/Encoding/UTF8.hs`, `Parser/CharClass.hs`, the head of `Lexer.x` | Reading characters: bytes as text, and the class of each character |
| `token_chirho` | `Lexer.x`, `data Token` | Tokens |
| `lexer_chirho` and its folder | `Parser/Lexer.x`, `Parser/String.hs` | Tokens and layout, literals, pragmas |
| `state_chirho` | `Lexer.x`, `PState` and `P` | Parser state: where it is, the open blocks, what extensions are on, the errors so far |
| `grammar_chirho/*.y` | `Parser.y` | Grammar: GHC's tokens and productions in GHC's order, with Rust in the braces |
| `build.rs`, `build_chirho/` | the program Happy | Making the parser: LALR(1) tables and a function for each production |
| `parser_chirho` | Happy's `GenericTemplate.hs` | Runs the tables; the functions to call from outside |
| `ambiguous_chirho`, `builders_chirho` | `PostProcess.hs`, `ECP`, `DisambECP`, `DisambTD` | Ambiguous phrases: what may still turn out to be an expression, a command or a pattern |
| `post_process_chirho/` | `Parser/PostProcess.hs` | Types, declarations, modules, and the checks a grammar cannot make |
| `message_chirho` | `Parser/Errors/Types.hs`, `Types/Error/Codes.hs` | Messages: the errors, with GHC's codes |

## Making the parser

```mermaid
flowchart LR
  A["grammar_chirho/a … g_chirho.y"] --> B["build_chirho/grammar_chirho.rs<br/>reads the files, gives each use of a rule<br/>with parameters a nonterminal of its own"]
  B --> C["automaton_chirho.rs<br/>LALR(1) tables; a conflict stops the build,<br/>as GHC's %expect 0 does"]
  C --> D["emit_chirho.rs<br/>OUT_DIR/grammar_chirho.bin: the tables<br/>OUT_DIR/grammar_chirho.rs: a function for each production"]
  D --> E["parser_chirho/generated_chirho.rs includes both"]
```

The order of tokens and productions is GHC's because it decides which reduction is a state's default, and so what has been read by the time an error is found.

## Reading a file

```mermaid
flowchart TD
  A["the file's bytes"] --> B["decode_source_chirho<br/>a byte that is no part of a character becomes NUL"]
  B --> C["parse_module_chirho(source, file, options)<br/>and one function for each of GHC's other parsers"]
  C --> D["next token: lexer_chirho<br/>layout: a block opens after where, let, do, of; closes by indentation"]
  D --> E{"what do the tables say<br/>of this token in this state?"}
  E -->|shift| D
  E -->|reduce| F["the production's function:<br/>a node of the tree, or a phrase whose kind is still open"]
  F --> E
  E -->|nothing| G["try error in its place: a block closes<br/>where what follows cannot belong to it"]
  G --> E
  G -->|not possible| H["the errors"]
  F --> I["when a phrase's kind is known: expression_chirho,<br/>command_chirho, pattern_builder_chirho, tree_type_chirho"]
  I --> E
  E -->|accept| J{"any error recorded on the way?"}
  J -->|no| K["the tree, LChirho&lt;HsModuleChirho&lt;PsChirho&gt;&gt;"]
  J -->|yes| H
```

- The next token is read as soon as the one before is shifted, before any reduction that needs no look at it, as in Happy's parsers. The layout algorithm sees the difference.
- `error_chirho` records an error and goes on, `fatal_chirho` stops. A file is accepted only when nothing was recorded.
- Trees nest as deep as their source, and are built, read and dropped by functions that call themselves. Whoever parses sources it does not know gives the thread a large stack.

## What is different from GHC's own tree

| | |
|---|---|
| Left out | Annotations for printing a source back exactly, source spellings of literals, documentation comments. |
| Left out | Warnings of the lexer and the parser, such as tabs or an operator whose meaning depends on spaces. |
| Left out | GHC's alternative layout rule, `AlternativeLayoutRule`, which is undocumented and kept for experiments. The Backpack productions are in the tables, and nothing begins at them. |
| Not from here | The words of an error message are ours. Its code and its place are GHC's. |

## Comparing with GHC

```mermaid
flowchart LR
  A["reference-chirho/ghc-trees-chirho/<br/>ghc_trees_chirho.py"] --> B["ParsedTreesChirho.hs, a program over GHC's API:<br/>each tree as text, a node to a line;<br/>its digest without and with places; or the errors"]
  B --> C["files-9.14.1-chirho.tsv, sources-9.14.1-chirho.tsv<br/>grammar-9.14.1-chirho.y"]
  D["tests/ghc_trees_chirho/shape_chirho.rs<br/>our tree in the same form"] --> E["tests/ghc_trees_chirho.rs"]
  C --> E
```

`cargo test -p haskelujah-parser --test ghc_trees_chirho` compares 5,173 sources in under two seconds: the GHC tests and library sources that this repository holds, and 1,505 tests of GHC's for rarer syntax. For each, our parser gives the same tree with the same places, or the same error codes at the same places. The same test makes the tables from GHC's grammar and finds them equal to ours.

For any other set of files, let `ParsedTreesChirho.hs` write a table and give it to `cargo run --release -p haskelujah-parser --example ghc_trees_chirho compare <table>`. On 2026-12-23 that was 16,365 Haskell files of GHC's source tree: its tests, libraries, tools and the compiler itself.

| GHC | Files | We answer |
|---|---|---|
| accepts | 15,797 | the same tree with the same places for 15,794, the same tree with one end or place different for 3 |
| refuses | 395 | the same errors at the same places for all 395 |
| skipped | 173 | not compared: GHC refuses the file's options, or the file names a preprocessor of its own |

The three are GHC's own oddities. `parser/should_compile/T15279.hs` has a function that goes on in an included file, and GHC then has no place for it. `indexed-types/should_fail/T14230.hs` and `T14230a.hs` have a class instance that ends in an associated data instance with only a kind, whose kind GHC leaves out of the instance's place.
