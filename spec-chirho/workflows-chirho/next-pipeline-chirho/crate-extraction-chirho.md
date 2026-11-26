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
