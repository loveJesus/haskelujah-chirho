<!-- For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV) -->

# Next library ladder resumption

L.J. resumed the fleet on December 14. The November 25 library ladder and its gates govern. Start at `39eddfc7` on `next-pipeline-chirho`. Claude owns the Next build, work list and scoreboard. Claude2 owns the Rust treatment of hsc2hs inputs. GPT owns review, comparison against GHC and the canonical ledger. One local compiler runs at a time.

- [x] Reconcile the shutdown checkpoint and the active worktrees. Keep the old s0 checkout intact.
- [x] Build both extracted crates. Execute the focused IO cases, the complete Next and shared lowerer suites and the moved native driver tests. Record actual failures.
  - 2026-12-14: At `1c83b9cc`, all 229 Next tests passed after fixes. See rows 766 and 768.
- [x] Review dictionary wakeups and evidence under generalization. Measure the 2,000 binding case.
  - 2026-12-14: The work list examined 4,201 constraints for 2,100 bindings. The existing HIR limit stops the generated 8,400-binding case.
- [x] Run GHC 9.14.1 on the original 34 sequencing inputs and compare the real Next CLI with those results. Keep unsupported cases separate from rejections and successful runs.
  - 2026-12-14: See `f4d3d3d0` and row 773 for the six declined cases.
- [x] Recheck the frozen check and run workloads on the new executable. Investigate wrong verdicts first.
  - 2026-12-14: The two check scripts agreed on all 353 classifications. GHC confirmed each of the five changes. Only the to-do example matched on the initial CLI.
- [x] Record what the embedded libraries can parse and rename and the blockers for the next work. Check hsc2hs inputs with the same front end.
  - 2026-12-14: Verified `4e5bc1e2` by rerunning the real CLI and matching both files. GHC's installed modules match the target after 13 re-export routes and the excluded GMP backend are accounted for. The first 26 hsc2hs sources still have 483 unread rows. See row 778.
- [x] Generate the primitive tables in a leaf crate at build time from GHC's own input, including array access and SIMD families. Compare types, operation names, effects, fixities and wrapper source with GHC. Keep runtime implementations separate. See row 774 and `c55c4594`.
- [x] Close the numeric pattern gap in the original programs. Use the checked comparison and conversion methods even under a hidden Prelude. Preserve rebindable names, demand, negative patterns and exact integers. GPT works on an isolated branch and Claude integrates into Next.
  - 2026-12-14: Integrated in `8fc53a0a`. Both the binary tree and to-do programs now match GHC. Row 776 records the remaining blockers.
- [x] Load the generated primitive interface and real wrapper source in Next. Keep the original compiler-unit identity and the type and term namespaces distinct. Make these inputs available to the library scoreboard.
  - 2026-12-14: At `fe2a638b` the compiler identifies original primitive exports and exposes wrapper text. These names still need representation checks.
- [x] Remove the new crate-wide suffix lint exceptions. Make the difference between rigid kinds and mutable links explicit. Separate IO completion from handle operations.
  - 2026-12-14: Removed both in `ec4511e1`. All 34 IO outcomes retained. See row 780.
- [x] Check the generated primitive signatures with the type checker. Preserve representation, multiplicity, binding order and visible argument rules. Unsupported and uncoded primitives cannot execute.
  - 2026-12-14: All 1,566 exported identities and their types compared against GHC 9.14.1, with roles, hidden arguments, multiplicities and contexts. See row 779 and `e6b2007a`.
- [x] Capture GHC 9.14.1's installed exports per library module, including original names, parents and namespaces. Use them only as a reference for the library scoreboard.
  - 2026-12-14: `b93ce003` covers 523 installed module entries. Source-derived comparison is pending.
- [ ] Measure the step-limited examples. Check where evaluation repeats work and what changes preserve lazy demand and bounded execution. Claude2 owns the runtime investigation.
- [x] Read the actual generated wrapper declarations through the Haskell parser. Check their type signatures against the imported primitive types in a bounded arena, compare exports against GHC and retain refusals without code credit.
  - 2026-12-14: `bad2fc60` and `fa459b47` match all 734 Haskell wrapper signatures against GHC 9.14.1. The complete source still needs pragma checking before the library report advances. See row 783.
- [x] Check the actual Haskell bodies using typed dependencies and the same solver as ordinary source. Preserve the type, evidence and execution boundaries. Compare negative examples with GHC.
  - 2026-12-14: `4fb8ced9` checks all 734 generated wrapper bodies with typed dependencies. 42 controls compared with GHC, including two explicit limitations for coercions. No executable credit. See row 785.
- [x] Compare Next on the two complete GHC typecheck directories. Keep accepted, refused, unsupported and abnormal outcomes separate. Investigate opposing answers on the unchanged inputs.
  - 2026-12-14: `4fb8ced9` on all 1,705 inputs left 1,515 unsupported. Of 190 definite answers, 167 agreed with GHC on compilation, 22 were false refusals and one a false acceptance. See row 787 and the 190-row reference. Parser and boot file work follow.
- [ ] Check the companion boot interface when reading a home module. Compare real signatures, names, exports and failure behavior with GHC. Never supply values from signatures.
- [ ] Compare exported library types by original identity against installed GHC interfaces, with explicit blockers for unknown forms.
- [ ] Work through the top parser blocks and verify the renamed and typed counts against the installed modules. Record any remaining mismatches.
- [ ] Advance the highest-impact blocker, test it against real sources and update the November 25 ladder with results and remaining limits.
