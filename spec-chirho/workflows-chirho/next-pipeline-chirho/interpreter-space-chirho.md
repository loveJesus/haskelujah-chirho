<!-- For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV) -->

# Interpreter Space Chirho

Ledger 782. Four of the 13 original Next run cases stop at the ordinary 5M step limit:
`fib 42`, `ack 3 11`, `tak 30 20 10` and `qsort [1..1000]`. Those stops are correct. What
was wrong was the space and time the interpreter spent reaching them. This document covers
the measurements, the faithful fixes in `crates/haskelujah-runtime-chirho/src/eval_chirho/machine_chirho/`
and the work still to do. Limits, budgets and exhaustion are unchanged.

## The stops are inherent

Exact call counts come from the programs' recurrences. Steps per call are fitted on scaled
copies of each program.

| program | source-level work | steps per unit | steps to finish |
|---|---|---|---|
| `fib 42` | 866,988,873 calls | 101.2 | about 87.7G |
| `ack 3 11` | 178,875,096 calls | 97.6 | about 17.5G |
| `tak 30 20 10` | 101,203,161 calls | 55.5 | about 5.6G |
| `qsort [1..1000]` | 999,000 predicate tests | 52 | about 52M |

Every one needs far more than 5M steps, so a resource stop is the right outcome.

The steps per call can come down faithfully. A `fib` call spends about 3.3 `fromInteger`
calls through the `Num` dictionary and 1.8 dictionary `==` calls for literal patterns. It
also enters an evaluated `I#` 8.4 times and allocates about 7 thunks, some of them
`next_match_*` fallthrough thunks. GHC avoids that work in Core with `shortCutLit`,
`tidyNPat` and join points. Those three checked-Core changes need the elaborated type at the
literal, so they are queued with the integer-pattern work behind the library ladder.

## What the run cost before

Measured at base `b93ce003` with a dev build, running each program to the 5M-step stop:

- **The code table grew by about one entry for every two steps.** Every closure the loop
  entered, and every `try#` result, became a new `EnterChirho` or `LitChirho` instruction:
  2,330,051 entries for `fib 42`.
- **Every entered closure was a collector root until the run ended.** The code roots index
  every instruction, so all those addresses were pinned: 1,371,633 objects were still live
  after the last collection.
- **Collection was quadratic.** Each collection marks the pinned set and sweeps the whole
  heap. With collection switched off, the same runs took 2.57 s instead of 12.05 s for `fib`
  and 1.81 s instead of 29.76 s for `qsort`: collection was 79% and 94% of the wall time.
- **Nine copies of nested evaluation hid the interrupted stack in Rust locals.** The
  collector could not see it. Three copies (`interact`, `modifyIORef#` and `modifySTRef#`)
  also dropped that stack when the nested run failed, so the enclosing `catch` was lost.
- **`bracket#` and `finally#` turned every failure into an exception message,** the step
  limit included. A resource stop could be caught by a handler, or end the run reported as
  an execution error.

## Resuming the loop

A step that continues at a closure or value outside the static code now leaves it in one of
two registers, read at reserved code indexes (`resume_chirho.rs`). The code table keeps the
size the lowering gave it. A waiting address is a root only until the next step takes it,
and that step costs what the appended instruction cost, so step counts do not change. When a
step fails, the error path drops any resume it left before unwinding to a handler.

```mermaid
flowchart TD
    A[Step continues at a closure or value] --> B{Kind}
    B -->|closure| C[emit_enter_chirho: enter register, reserved index]
    B -->|value, such as a try# result| D[emit_lit_code_chirho: return register, reserved index]
    C --> E[Next step: fetch_chirho takes the register]
    D --> E
    E --> F[Same instruction, same one step]
    G[Static code index] --> H[fetch_chirho clones the lowered instruction]
    I[Step fails] --> J[Drop the waiting resume, then unwind to a handler]
```

## Nested runs

All nine nested-run copies are one helper now, `run_nested_chirho` (`nested_chirho.rs`). It
keeps the interrupted stack, registers and waiting resume in the machine, together with the
values the primitive still needs. It restores them on every outcome. `bracket#`, `finally#`,
`interact` and `modifyIORef#`/`modifySTRef#` live in `control_chirho.rs`; the two modify
primitives share one implementation, as they share one store.

`eval_prim_chirho` keeps a primitive's heap operands as roots while the primitive runs. Its
operand frame is gone by then, and a nested run inside may collect.

The primitive helpers keep heap addresses in Rust locals across nested runs. So every
closure entered while a nested run is active stays a root until the outer run ends, as every
entered closure used to. Only nested runs pay that cost, and they are rare.

`bracket#` and `finally#` keep their old behaviour, with one exception. A failure inside
still runs the release or cleanup and comes back as an exception, but the step limit now
passes through unchanged and stays a resource stop.

```mermaid
flowchart TD
    A[Primitive needs a closure in WHNF] --> B[run_nested_chirho]
    B --> C[Suspend stack, registers, resume and kept values as roots]
    C --> D[Fresh stack with the primitive's frames]
    D --> E[Inner run]
    E --> F[Restore everything suspended]
    F --> G{Outcome}
    G -->|value| H[Primitive goes on]
    G -->|exception| I[Back to the caller's own stack: its catch frame handles it]
    G -->|step limit| J[Resource stop, through every handler]
    K[bracket# or finally#] --> L{Inner failure}
    L -->|exception or other failure| M[Run the release or cleanup, rethrow as an exception]
    L -->|step limit| J
```

Which programs reach the three sites that used to lose the handler:

- **`modifySTRef`:** reached from source through the old pipeline's own `runST` form. The
  driver test `modify_stref_error_reaches_the_enclosing_handler_chirho` fails at the base and
  passes now.
- **`modifyIORef` and `interact`:** no source reaches them. The old pipeline's prelude defines
  both lazily in Haskell (`readIORef >>= writeIORef . f` and `getContents >>= putStr . f`). A
  probe of the lowered code for programs that use them finds no `ModifyIORef` or `Interact`
  primitive. The machine tests cover both sites.
- **The Next pipeline:** reaches none of these sites.

GHC 9.14.1 prints `caught` then `after` for both of these programs, with stdin `input`:

```haskell
import Control.Exception
import Data.IORef
boom :: Int -> Int
boom _ = error "boom"
main :: IO ()
main = do
  catch (do { r <- newIORef (1 :: Int); modifyIORef r boom; v <- readIORef r; putStrLn (show v) }) (\e -> const (putStrLn "caught") (e :: SomeException))
  putStrLn "after"
```

```haskell
import Control.Exception
main :: IO ()
main = do
  catch (interact (\_ -> error "boom")) (\e -> const (putStrLn "caught") (e :: SomeException))
  putStrLn "after"
```

## The root set

`roots_chirho.rs` gathers the roots for a collection:

```mermaid
flowchart LR
    A[collect_roots_chirho] --> B[Live stack frames and argument registers]
    A --> C[Suspended runs: stacks, registers, resumes, kept values]
    A --> D[Waiting resume registers]
    A --> E[Operands of primitives being evaluated]
    A --> F[Code roots: constants in the static code, plus closures entered during nested runs]
    A --> G[IORef and TVar contents]
    A --> H[Pending allocations at the safepoint]
```

## Collection pacing

The Next IO entry takes a collection setting internally (`run_core_collecting_chirho`). Its
test runs every runnable fixture twice: once with ordinary pacing and once collecting at
every allocation. Outcome, output, steps and allocation count must all match. Collecting at
every allocation costs too much above 5,000 allocations while the heap keeps every swept
slot, so the 38 runnable fixtures under that cap are compared. The cap goes once swept slots
are reused.

## Results

Same base and build, after the change. Peak memory and wall time are single runs under `/usr/bin/time -l`:

| program | code table | live after last collection | peak memory | wall time |
|---|---|---|---|---|
| `fib 42` | 2,330,051 → 1,208 | 1,371,633 → 452 | 626 → 180 MB | 12.05 → 2.49 s |
| `ack 3 11` | 2,282,814 → 1,229 | 1,435,386 → 2,692 | 693 → 186 MB | 16.49 → 2.72 s |
| `tak 30 20 10` | 2,230,892 → 1,204 | 1,327,093 → 794 | 650 → 158 MB | 20.19 → 2.54 s |
| `qsort [1..1000]` | 1,994,437 → 1,344 | 1,119,559 → 8,028 | 566 → 133 MB | 29.76 → 2.59 s |

- **Steps are identical.** Of 440 sources (the 427 Haskell files in the Next crate, fixtures
  and library inputs both, plus the 6 bench programs and the 7 examples), 51 run. All 51 give
  the same outcome, step count and output before and after. The other 389 stop at compile
  time with the same messages.
- **Time:** the 51 runs together went from 83.0 s to 14.4 s, as the runner times them.

The reproducible measurement is a test. Run it with:

`./cargo-chirho -- test -p haskelujah-next --lib discarded_work -- --nocapture`

It prints these counts for the `fib` benchmark at two sizes:

| run | steps | code table | allocations | collections | live after last |
|---|---|---|---|---|---|
| `fib 14` base | 123,628 | 58,763 | 46,937 | 8 | 32,950 |
| `fib 14` now | 123,628 | 1,208 | 46,937 | 8 | 237 |
| `fib 18` base | 846,428 | 395,422 | 319,840 | 56 | 230,053 |
| `fib 18` now | 846,428 | 1,208 | 319,840 | 56 | 273 |

## Still to do

- **Reuse swept heap slots.** The heap still keeps one slot per allocation: 1,887,933 slots
  for `fib 42`, most of them swept. That is most of the remaining peak memory, and each sweep
  still visits them all. The heap is shared beyond the interpreter, so reuse first needs
  every consumer that can hold an address across a collection, and a check that a reused
  slot is never read through a stale alias.
- **Pace collection by the live set,** with an upper bound, reclaiming before any heap cap so
  that pacing never causes a false resource failure.
- **Keep shrinking `eval_chirho.rs`.** It is down from 5,578 to 5,099 lines and still over
  the 1,500-line limit; that is its own tasklist unit. Its 11 Clippy warnings are all in code
  this change did not touch.
