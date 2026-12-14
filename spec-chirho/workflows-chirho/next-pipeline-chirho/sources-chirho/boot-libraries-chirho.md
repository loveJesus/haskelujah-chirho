<!-- For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV) -->

# Next: GHC's own libraries inside the compiler

Crate `crates/haskelujah-bootlib-chirho` (package `haskelujah-bootlib`, depends on `haskelujah-cpp` and `haskelujah-flags`). It carries the unmodified source of GHC 9.14.1's `ghc-internal`, `ghc-prim` and `base`, and answers for a target: which modules each package compiles, where their sources are, which packages a source can see, which flags a source is compiled with, and what the source looks like after the preprocessor. A drop-in replacement for GHC has to compile these same sources, so they are embedded whole and nothing in them is rewritten.

The crate reads no file at run time and needs no GHC. GHC is used only to write and to check the reference files the tests compare with.

## Vendoring

```mermaid
flowchart TD
  A["ghc-9.14.1-src.tar.xz<br/>SHA-256 checked first"] --> B["reference-chirho/vendor_chirho.py"]
  C["An installed GHC 9.14.1 for the target:<br/>five headers its build generated"] --> B
  B --> D["vendor-chirho/ghc-9.14.1/: the three libraries, GHC's LICENSE,<br/>two runtime headers"]
  B --> E["vendor-chirho/ghc-9.14.1-aarch64-apple-darwin/:<br/>the generated headers"]
  B --> F["vendor-chirho/SHA256SUMS-chirho"]
  B --> G["src/embedded_chirho.rs: one include_str! per file the compiler reads,<br/>sorted by path"]
  D --> H["vendored_files_are_the_listed_ones_chirho,<br/>embedded_files_are_vendored_ones_chirho<br/>src/tests_chirho/vendored_chirho.rs"]
  E --> H
  F --> H
  G --> H
```

`vendor-chirho/README-chirho.md` says what is vendored, from where, what is left out and under which licences. `files_chirho.rs` looks a file up by its path under `vendor-chirho/`. `EmbeddedReaderChirho` gives the preprocessor those files as a file system: a relative path is in the package's directory, an absolute one starts at `vendor-chirho/`, and a path that leaves the tree is not found.

## Planning a package

```mermaid
flowchart TD
  A["BootLibraryChirho::plan_chirho(package, target, build platform)<br/>package_chirho.rs"] --> B["BootPackageChirho::library_chirho: the package's cabal file,<br/>embedded, for the target"]
  B --> C["evaluate_chirho(text, CabalEnvironmentChirho)<br/>cabal_chirho.rs"]
  C --> C1["Fill in configure's @Name@ values"]
  C1 --> C2["layout_chirho.rs: lines to fields and sections by indentation"]
  C2 --> C3["collect_chirho: the library's own fields, then each if, elif and else<br/>whose condition holds"]
  C3 --> C4["condition_chirho.rs: flag(), os(), arch(), impl(), true, false,<br/>with !, && and ||"]
  C4 --> D["LibraryChirho: name, version, exposed and other modules, reexports,<br/>source and include directories, cpp-options, language, extensions, ghc-options, build-depends"]
  D --> E["For each build-depends entry: add_dependency_chirho"]
  E --> E1["Its version: the embedded package's own cabal file,<br/>or the profile's for rts"]
  E1 --> E2["The version must be in the range the cabal file asks for"]
  E2 --> E3["Its include directories, then its own dependencies',<br/>each package once"]
  E3 --> F["BootLibraryChirho: the library, the packages its sources see with their versions,<br/>the -I directories in GHC's order, the preprocessor's limits"]
```

The reader follows Cabal's rules for exactly what these three files use and stops at anything else: an unknown field, section, condition test, operating system or architecture, a second library, or a flag the file does not declare is an error with its line, not something passed over. `BootProfileChirho` holds what a target fixes: Cabal's names for the system and architecture, the preprocessor's platform, the version of GHC's `rts` package and the directory of the generated headers. `ghc-internal` is built with the flag `bignum-native`, the bignum backend written in Haskell; GHC's own build uses GMP.

`module_source_chirho` finds a module's `.hs` or `.hsc` file in the source directories as Cabal searches them, and `boot_source_chirho` its `.hs-boot` file. A `.hsc` module stays in the list with its file, and `ready_chirho` has hsc2hs read it in typing mode first (see below and `hsc2hs-chirho.md`).

## Preprocessing a source

```mermaid
flowchart TD
  A["BootLibraryChirho::preprocess_chirho(path in the package, text, SourceOptionsChirho)<br/>package_chirho.rs"] --> B["The words: the cabal file's cpp-options, then the source's own"]
  B --> C["The -I directories of the plan"]
  C --> D["ghcversion.h of the target's generated headers"]
  D --> E["The package version macros of the packages in build-depends"]
  E --> F["The target's and the build platform's macros; the assertion macro<br/>when the caller says assertions are ignored"]
  F --> G["ghc_preprocess_chirho, reading through EmbeddedReaderChirho<br/>(crate haskelujah-cpp)"]
  G --> H["GHC's output for the source, or an error with file, line and kind"]
```

Every input of a run comes from the plan or from the caller. `SourceOptionsChirho` has no default: the words a source's own `OPTIONS_GHC` adds and whether assertions are ignored depend on flags the caller knows. Whether the preprocessor runs at all for a source is decided one level up, by the source's header.

## Making a source ready for the parser

```mermaid
flowchart TD
  A["BootLibraryChirho::session_chirho(the caller's words)<br/>source_chirho.rs"] --> B["SessionChirho: the caller's words, then the cabal file's default-language,<br/>default-extensions and ghc-options, in the order Cabal passes them"]
  B --> C["BootLibraryChirho::ready_chirho(path in the package, text, session)"]
  C --> K{"How does the name end?"}
  K -->|".hsc"| K1["hsc2hs in typing mode (hsc2hs-chirho.md):<br/>its Haskell under the same name, the module marked typed"]
  K1 --> D
  K -->|"anything else but<br/>.hs and .hs-boot"| K2["UnsupportedKindChirho:<br/>nothing of the file is read"]
  K -->|".hs, .hs-boot"| D["The header of the source as written, on top of the session<br/>(crate haskelujah-flags)"]
  D --> E{"Is CPP on?"}
  E -->|"no"| F["ReadySourceChirho: the text as written, behind a byte order mark<br/>if it starts with one, with those flags"]
  E -->|"yes"| G["preprocess_chirho with the preprocessor words and the<br/>assertion setting of those flags"]
  G --> H["The header of the output, on top of the written header's flags:<br/>only a fault in it counts"]
  H --> I["The header of the output, on top of the session"]
  I --> J["ReadySourceChirho: the output, with these last flags"]
```

This is `preprocessPipeline` of GHC's `compiler/GHC/Driver/Pipeline.hs`, step for step. GHC 9.14.1 was run on what each step implies, and the tests hold those runs:

- **The name says the kind before anything is read.** Given a `.hsc` file, GHC reads none of it: it takes the file for a linker input and stops with "no input files". Cabal runs `hsc2hs` first and gives GHC the Haskell that comes out. Such a file has preprocessor lines and often a `LANGUAGE CPP` header of its own (`GHC/Internal/Clock.hsc`), so reading it as Haskell would preprocess text that is not Haskell yet. So the entry has hsc2hs read it first, in typing mode, and gives the steps below the Haskell that comes out, under the `.hsc` name. `hsc_chirho` marks the module, and nothing of it may be credited beyond typed. Every other ending but `.hs` and `.hs-boot` is refused as a kind it does not read.
- **One byte order mark at the start of a file is dropped.** GHC drops it before its header reader and its parser see the text, and clang drops it before the first line. A source that starts with one and turns CPP on is preprocessed, and GHC's whole output for such a source is a control. Without CPP the text for the parser starts behind the mark, and `dropped_prefix_chirho` says how many bytes that is, so a place in the text can be given as a place in the file.
- **The written header decides the run.** A `-D` word in an `OPTIONS_GHC` pragma of the header reaches the preprocessor. The same pragma behind `#if 1` comes too late for it, and the macro stays unexpanded.
- **The flags a source is compiled with are read from the output.** A `LANGUAGE` pragma in the live branch of a `#if` counts and one in the dead branch does not: GHC compiled a module that needs the extension its live branch names, and stopped at an unknown name once the branches were swapped.
- **No flag is applied twice.** The last reading starts again from the package's flags, not from the written header's.
- **The reading in between is kept for its faults only.** Given `-optP-DSafe=Trustworthy`, GHC stops at a source whose header says `Safe`: the output names one Safe Haskell mode and the written header another.

An `-I` flag among the flags of a source that uses CPP is refused as not placed yet. GHC puts such a directory after the package's own and before its dependencies', and the plan keeps those as one list. No embedded source has one.

## How it is checked

```mermaid
flowchart LR
  A["vendor-chirho/ sources and<br/>reference-chirho/controls-chirho/"] --> B["reference-chirho/compare_ghc_chirho.py<br/>(needs GHC 9.14.1)"]
  B -->|"ghc -E per source, in the package's context"| C["GHC's output and its own command"]
  B -->|"examples/preprocess_chirho of haskelujah-cpp, same words"| D["This compiler's output"]
  C --> E{"Equal bytes, or both<br/>refuse at one line"}
  D --> E
  E -->|"--write"| F["ghc-cpp-9.14.1-aarch64-darwin-chirho.txt: one line per source<br/>ghc-pkg-9.14.1-aarch64-darwin-chirho.txt: the installed packages<br/>controls-chirho/expected-chirho/: GHC's output for each control"]
  F --> G["cargo test -p haskelujah-bootlib<br/>(no GHC)"]
  A --> G
```

- **Against GHC.** The script runs `ghc -E` on every source of the three libraries, with the flags Cabal gives GHC for the package (`-hide-all-packages`, one `-package` for each dependency, the cabal file's `cpp-options` and include directories), and requires GHC's printed preprocessor command to be the one this crate follows. Outputs must be equal byte for byte, GHC's file of package macros included. A source GHC's preprocessor refuses must be refused here at the same file and line. What GHC did with each source is kept in one line: preprocessed it, left it alone, or rejected it.
- **Headers, without GHC.** `headers_decide_as_ghc_did_chirho` reads the header of every embedded source on top of its package's flags and requires GHC's decision for it: the preprocessor ran on exactly those sources, assertions were ignored in exactly those runs, and GHC rejected exactly the sources whose header is faulty here.
- **Outputs, without GHC.** `embedded_sources_preprocess_as_ghc_did_chirho` makes every source ready through `ready_chirho`, with nothing fed in by hand. A source GHC preprocessed must give an output with the SHA-256 of GHC's; one GHC left alone must come back as it is written; one GHC rejected must be a fault of the source. Host paths in line markers are cut to their file names on both sides first; nothing else is changed. `every_source_was_measured_chirho` fails when a source was left out of the comparison.
- **Controls.** Five small sources in `reference-chirho/controls-chirho/` show what a source sees, each run as a `ghc-internal` source and as a `base` source: the versions of the packages it can see and no others; the platform, word size and header values; a forced include that holds a declaration and a macro; the assertion macro; and a byte order mark in front of the header. GHC's whole output for each is kept. The tests make each control ready as a module is made ready, so its own header decides the run, compare the result with GHC's output and name the lines that matter.
- **The cabal files.** The modules, hidden modules, reexports and versions the reader finds are compared with what `ghc-pkg` reports for the installed packages. Because the installed `ghc-internal` was built with GMP, that comparison evaluates the file with `bignum-gmp`, and a second test pins how this compiler's choice differs from it.
- **Fail closed.** One-fault cabal samples must each stop the reader at the faulty line. A missing header, an unknown preprocessor word and each of the three budgets must end a run with the right kind of error. A word of the caller's that the flag table does not hold is refused. Every `.hsc` module the target builds is read in typing mode and marked, and a name that is no source's is refused, whatever the text says.

Measured with GHC 9.14.1 on 64-bit ARM macOS on 2026-12-04: 552 library sources and 10 control runs. GHC ran its preprocessor on 111 of the 562. For 110 the output here is GHC's byte for byte. Both refuse `GHC/Internal/Bignum/Backend/Check.hs` at line 26, an `#error` in a module that only a build with the flag `bignum-check` compiles. GHC ran no preprocessor on 449, and rejected 2 that name an extension this target does not have (`JavaScriptFFI`). The tests without GHC reproduce every one of the 562 from the kept file.
