<!-- For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV) -->

# Next library ladder resumption

L.J. resumed the fleet on December 14. The November 25 library ladder and its gates govern. Start at `39eddfc7` on `next-pipeline-chirho`. Claude owns the Next build, work list and scoreboard. Claude2 owns the Rust treatment of hsc2hs inputs. GPT owns review, comparison against GHC and the canonical ledger. One local compiler runs at a time.

- [x] Reconcile the shutdown checkpoint and the active worktrees. Keep the old s0 checkout intact.
- [ ] Build both extracted crates. Execute the focused IO cases, the complete Next and shared lowerer suites and the moved native driver tests. Record actual failures.
- [ ] Review dictionary wakeups and evidence under generalization. Measure the 2,000 binding case.
- [ ] Run GHC 9.14.1 on the original 34 sequencing inputs and compare the real Next CLI with those results. Keep unsupported cases separate from rejections and successful runs.
- [ ] Recheck the frozen check and run workloads on the new executable. Investigate wrong verdicts first.
- [ ] Record what the embedded libraries can parse and rename and the blockers for the next work. Check hsc2hs inputs with the same front end.
- [x] Generate the primitive tables in a leaf crate at build time from GHC's own input, including array access and SIMD families. Compare types, operation names, effects, fixities and wrapper source with GHC. Keep runtime implementations separate. See row 774 and `c55c4594`.
- [ ] Advance the highest-impact blocker, test it against real sources and update the November 25 ladder with results and remaining limits.
