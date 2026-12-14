<!-- For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV) -->

# Next crate boundary Chirho

`haskelujah-next` owns the checked frontend, source library assets, and interpreter entry points. The CLI calls it directly. The driver re-exports the existing `next_chirho` module and the shared lowerer's public API, so downstream imports can continue to use their existing paths.

```mermaid
flowchart LR
    cli_chirho[CLI] --> next_chirho[Next checker and run entry]
    cli_chirho --> driver_chirho[Legacy driver and native backends]
    driver_chirho --> next_chirho
    next_chirho --> check_chirho[HIR and TC]
    next_chirho --> stg_chirho[Shared Core to STG lowerer]
    driver_chirho --> stg_chirho
    stg_chirho --> runtime_chirho[Interpreter runtime]
```

Run the focused suites and lint through the canonical build launcher. For a retained worktree, pass its path with `--worktree-chirho`.

```sh
./cargo-chirho -- test --locked --offline -j2 -p haskelujah-next -p haskelujah-stg-lower --lib
./cargo-chirho -- clippy --locked --offline -j2 -p haskelujah-next -p haskelujah-stg-lower --all-targets -- -D warnings
./cargo-chirho -- test --locked --offline -j2 -p haskelujah-driver --lib next_native_tests_chirho
```

The first two commands use a dependency tree without the driver, LLVM, Wasm, or Cranelift. The six checks that exercise those native backends run in the driver suite. When measuring build time, distinguish an initial build, a rebuild after editing one source file, and an already up-to-date test executable.

## Measured, 2026-12-14

On the Mac, `-j4`, debug profile, local build cache, at `39eddfc7` with the repairs of that day.

| Build | Time |
| --- | --- |
| Tests of hir, tc, stg-lower and next from an empty cache (29 crates) | 10.1 s |
| The same after editing one source file | 1.3 to 2.6 s |
| Running the 229 next tests | 8.5 s |
| The whole command-line binary from an empty cache (255 crates) | 31.8 s |
| The same after editing a next source file | 3.2 s |

Before the split the next tests were part of the legacy driver's test target. Its last attempt, for unit 764, timed out in a 340-second build turn before a test ran.

`cargo tree -p haskelujah-next -e normal,build,dev` lists 29 crates. The legacy driver, LLVM, Wasm and Cranelift are not among them. `haskelujah-typing` is, as Core's type representation only.
