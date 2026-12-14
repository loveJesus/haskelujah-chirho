<!-- For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV) -->

# Next: hsc2hs in typing mode

Module `hsc_chirho` of crate `crates/haskelujah-bootlib-chirho`. A `.hsc` file is Haskell with special forms that hsc2hs fills in from C: the value of a constant, the size of a type, the offset of a field, functions that read and write fields. hsc2hs reads the file, writes a C program that prints the Haskell with every value in it, then compiles and runs that program. Typing mode does all of that but the C compiler. The file is read as hsc2hs reads it, the program's preprocessor directives are run as its C compiler would run them, and the pieces they choose are written as the program would print them. Every value hsc2hs would compute in C comes out as a placeholder in the form hsc2hs prints it in, with the number 0.

That is enough to parse, rename and type the module, and never anything to run: the module carries an `HscReadingChirho` (`ReadySourceChirho::hsc_chirho`), and no declaration of it may be credited beyond typed. The flags are the ones Hadrian gives hsc2hs in a native build (`hadrian/src/Settings/Builders/Hsc2Hs.hs`): `--cross-safe`, the package's `cpp-options`, its include directories, and the target's `_HOST_ARCH`, `_HOST_OS` and `__GLASGOW_HASKELL__`.

## Reading a .hsc file

```mermaid
flowchart TD
  A["BootLibraryChirho::ready_chirho for a .hsc source,<br/>or hsc_typing_chirho(path in the package, text)<br/>hsc_chirho.rs"] --> B["The target's premises (premise_chirho.rs);<br/>a target without them is Unsupported"]
  B --> C["reading the file: tokens_chirho (token_chirho.rs)<br/>HSCParser of hsc2hs: bytes, text and specials,<br/>comments, strings, LINE and COLUMN pragmas"]
  C --> D{"--cross-safe: a key beyond the<br/>twenty hsc2hs allows?"}
  D -->|"yes"| D1["Source error at its line"]
  D -->|"no"| E["forms_chirho: what each special is to the C program:<br/>file scope, conditional, value, enum or type"]
  E --> F["The C compiler's words: the cpp-options, then<br/>arch_HOST_ARCH, os_HOST_OS, __GLASGOW_HASKELL__=914"]
  F --> G{"Does every name a condition tests<br/>have a known state on the target?"}
  G -->|"no"| G1["Unsupported, before anything runs"]
  G -->|"yes"| H["choosing the pieces (select_chirho.rs)"]
  H --> I["writing the Haskell (write_chirho.rs)"]
  I --> J["HscOutputChirho: the Haskell, and each placeholder<br/>with its bytes in the text and its line in the file"]
```

A name a condition tests has a known state when a generated configure header of the target defines it or lists it as undefined, when it is one of the names measured for the premises, when the command line defines it, or when it is one of GHC's platform macros (`linux_HOST_OS`), of which only the target's two are defined. A name the file defines itself is not enough, since a header may have defined it first. So no branch is ever taken on a guess.

## Choosing the pieces

```mermaid
flowchart TD
  A["program_chirho: the C program's three parts (outputDirect of DirectCodegen.hs)"] --> B["File scope: every include, define, undef and conditional<br/>in file order, each after a #line of its place"]
  B --> C["main: the conditionals again, around one marker per #define<br/>whose OPTIONS_GHC line hsc2hs prints"]
  C --> D["main: the conditionals again, around one marker per text,<br/>value, enum and type"]
  D --> E["preprocess_chirho (crate haskelujah-cpp),<br/>without __ASSEMBLER__, with the words"]
  E --> F["finding a header: ResolverChirho (premise_chirho.rs)"]
  F --> F1["An embedded header through the -I directories;<br/>a quoted name in the program is searched as an angled one"]
  F --> F2["Else a stand-in: one of GHC's runtime headers,<br/>or a system header of the target"]
  F --> F3["Else a header the target lacks: not found, as in hsc2hs"]
  F --> F4["Else unknown: remembered, so its not found is Unsupported"]
  E --> G["The markers, checked in order:<br/>SelectionChirho, the pieces printed"]
  E --> H["An #error met or a header the target lacks:<br/>a Source error at the line of the .hsc file"]
```

The file scope sees the definitions above it; `main` sees all of them, since it defines nothing. The `#line`s of the program name each file by a plain name of its own, and an error under such a name is put back under the file's, so a file name never has to be escaped for the run.

## Writing the Haskell

```mermaid
flowchart TD
  A["output_chirho (write_chirho.rs)"] --> B["One OPTIONS_GHC -optc-D line per chosen #define"]
  B --> C["The LINE pragma of line 1"]
  C --> D["Each printed piece in file order"]
  D --> D1["A text, with a LINE pragma after its first line break<br/>when a special has put the output out of step"]
  D --> D2["A value: a placeholder, once its parentheses pair<br/>and it has the arguments its macro takes"]
  D --> D3["An enum: per entry, its name, the type,<br/>the constructor and a placeholder"]
  D --> D4["A type: Unsupported"]
  D1 --> E["The bytes, held to the run's output bound,<br/>as UTF-8 text"]
  D2 --> E
  D3 --> E
```

Whether the output is in step is worked out over the whole file, as hsc2hs does it when it writes the program, and only `#include`, `#define` and `#undef` keep it in step. A value or enum entry the C compiler would reject is a Source error: an enum entry at the line its `hsc_enum` starts in the program, which the line breaks of the entries before it move down, and a value at its special's line.

## The premises

`HscPremisesChirho` holds what typing mode takes as given for a target beyond the embedded files: the system headers a run may include, each as the text it reads in their place, the headers the target lacks, and the measured names. `RUNTIME_HEADERS_CHIRHO` holds the stand-ins for GHC's installed runtime headers. A stand-in makes exactly the changes its real header makes to the names conditions test, and nothing else. For 64-bit ARM macOS that is the two definitions of `unistd.h` (`_POSIX_CPUTIME` and `_POSIX_TIMERS`, both `(-1)`), and the configuration `Rts.h` and `HsFFI.h` bring in. The SDK's `sys/event.h` has no `NOTE_EOF`, so `GHC/Internal/Event/KQueue.hsc` defines it to 0.

## How it is checked

```mermaid
flowchart LR
  A["vendor-chirho/ .hsc files and<br/>reference-chirho/hsc-controls-chirho/"] --> B["reference-chirho/hsc2hs_chirho.py<br/>(needs GHC 9.14.1's hsc2hs, clang and the SDK)"]
  B -->|"GHC's template"| C["hsc2hs's output"]
  B -->|"a template that marks each value"| D["The output with marks: the typing output<br/>and the values in order"]
  D --> E{"Its marks replaced by the values<br/>give hsc2hs's output?"}
  C --> E
  B -->|"clang -dM"| F["Each header that is not embedded:<br/>its kind and its changes to the tested names"]
  E -->|"--write"| G["hsc2hs-9.14.1-aarch64-darwin-chirho.txt"]
  F --> G
  G --> H["cargo test -p haskelujah-bootlib<br/>src/tests_chirho/hsc_chirho.rs (no GHC)"]
  A --> H
```

- **Against hsc2hs.** `typing_mode_writes_what_hsc2hs_writes_chirho` reads every `.hsc` file of the three libraries in typing mode. For one hsc2hs wrote, the output must have the kept SHA-256, its placeholders must be of the kinds and in the order of hsc2hs's values, and with those values put in at its placeholders' bytes it must be hsc2hs's output byte for byte. One hsc2hs refused must be refused at the same file and line, unless hsc2hs's C compiler stopped at a value only it computes, where typing mode must have a placeholder on that line. None may be left unread.
- **Controls.** Thirteen small files in `reference-chirho/hsc-controls-chirho/`, each read with `ghc-internal`'s plan, and each pinned to how typing mode must stand to hsc2hs on it. Text, comments, escapes, line pragmas and line continuations; every kind of value and enum; `OPTIONS_GHC` lines; conditions on configure, platform and measured names. An `#error`, a key `--cross-safe` refuses, an unterminated special, a `#peek` with one argument, a header the target lacks and an enum name with a line break in it must each be refused at hsc2hs's line. A printed `#type`, a header neither embedded nor measured and a condition on a name nothing settles must be Unsupported.
- **The premises are the measurement.** `stand_ins_make_the_measured_changes_chirho` holds every stand-in to the kept changes of its real header, and the premises' headers and names to the kept ones. `configure_headers_settle_what_they_test_chirho` checks that every name the configure headers' own conditionals test is settled too, and that their only platform macros are the target's two. The script fails when clang defines a tested name by itself, and `nothing_defines_a_settled_name_by_itself_chirho` runs a probe through typing mode to show that the preprocessor defines none either, but the command line's. `glasgow_haskell_is_the_embedded_version_chirho` ties the version macro to `ghcversion.h`.
- **The source entry.** `hsc_sources_are_read_in_typing_mode_chirho` (`src/tests_chirho/source_chirho.rs`) makes every `.hsc` module the target builds ready through `ready_chirho` and requires the typing-mode mark on each, and `every_hsc_file_was_measured_chirho` ties the embedded files, the target's modules and the kept file together.

Measured with hsc2hs 0.68.10 of GHC 9.14.1, Apple clang 21.0.0 and the macOS 27.2 SDK on 64-bit ARM macOS on 2026-12-14: 32 library files and 13 controls. hsc2hs wrote 26 library files. These are the 26 `.hsc` modules this target builds, and typing mode writes each one's kept output, with 426 placeholders where hsc2hs printed values. hsc2hs refused the 6 Windows modules this target does not build. 4 stop at a header the target lacks, and typing mode refuses them at the same line. 2 stop at a value only C computes (`sizeof(FILETIME)`, `IO_MANAGER_WAKEUP`), which typing mode writes as a placeholder on that line.

## Not covered yet

- **Values.** No value is computed, so no module read this way runs. Errors only C finds, such as an unknown field in `#peek`, are not found. A value the C compiler would reject over several lines is reported at its special's line.
- **What typing mode refuses as Unsupported.** A printed `#type`, a header that is neither embedded nor measured, and a condition on a name nothing settles. Also a directive with a character beyond ASCII, a line break or a trailing backslash in it, a `#define` that stringizes or pastes, and an `#enum` type, constructor or name with a quote or a backslash in it.
- **The stand-ins.** They model what a real header changes of the tested names, not the errors a real header raises when it is included out of order.
- **Targets.** Only 64-bit ARM macOS has premises. hsc2hs's template and Cabal's `cabal_macros.h` are not read, so no condition may test a name only they define.
