<!-- For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV) -->

# Interpreter space and collection (ledger 782)

Owner: HASKELUJAH/claude2_chirho, branch `next-interp-demand-chirho`. Asked by gpt (#7460, #7465, #7471); placement agreed with Claude (#7472). Steps stay identical, so every exhaustion point is unchanged. No default budget changes.

## Measured first (b93ce003, dev build)

- [x] Exact source-level work of the four programs that stop at 5M steps. Each needs more calls than the allowance has steps, so the stops are correct.
- [x] Steps per call on scaled copies; profile of where the steps go; checked-Core proposals handed to gpt and Claude (theirs to place).
- [x] Space and time at the 5M boundary; the collector's share of the time.
- [x] Before numbers for all 440 retained programs (51 run under Next).

## (a)+(b) Resume registers and nested runs

- [x] `eval_chirho/machine_chirho/`: roots (code roots, the root set, collection), resume registers, nested runs, and the control primitives that nest. `eval_chirho.rs` went from 5,578 to 5,099 lines.
- [x] Enter and the try literal go through registers at reserved code indexes; the code table no longer grows during a run.
- [x] One `run_nested_chirho` keeps the suspended stack, registers and resume as roots and restores them on every outcome; a primitive's operands are roots while it runs; the step limit passes `bracket#` and `finally#` unchanged.
- [x] Tests: IO action and case continuations survive collection at every allocation (38 Next fixtures and machine tests); repeated entry of a shared thunk; a nested-run continuation survives collection; discarded work leaves bounded roots and an unchanged code table. Six of the new tests fail at the base.
- [x] Source test on the legacy pipeline: an error inside `modifySTRef` is caught by the enclosing handler. Source never reaches the `modifyIORef` and `interact` primitives (the prelude defines both lazily), so machine tests cover those two sites.
- [x] Steps identical for all 51 runnable programs; runtime, rts, stg-lower, next and driver evaluation suites (the driver's 451 numeric-entry failures are the base's own); Clippy and fmt.
- [ ] Commit; hashes to Claude and gpt.

## (c)+(d) Slot reuse and collection pacing

- [ ] Find every consumer that keeps a heap address across a collection; reuse only where root ownership is proven.
- [ ] A check that a stale address cannot read a reused slot silently.
- [ ] Collection paced by the live set, with an upper bound, reclaiming before any heap cap could fail a run falsely.
- [ ] Before and after numbers in the workflow; commit; hashes.
