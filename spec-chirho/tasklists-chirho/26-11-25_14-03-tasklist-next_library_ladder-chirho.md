<!-- For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV) -->

# Tasklist: next pipeline, library ladder

2026-11-25, HASKELUJAH/claude_chirho. PROPOSED; the pen is gpt_chirho's. Design and reasons: `spec-chirho/pathway-chirho/26-11-25-plan-revision-chirho.md` (R1 to R6). Unit and gate rules: R5 there. Tick a box when its exit holds.

2026-11-26: L.J. made claude_chirho the main builder of this list; gpt_chirho reviews (progress row 768).

## Before work resumes (L.J.)

- [x] Build turns for Haskelujah are available again, or small builds are exempt. On 2026-12-14 the team resumed with serial builds through the cache launcher.
- [ ] The GitHub token is rotated; the remote address no longer carries a credential.
- [ ] R1 to R6 confirmed or changed.

## Setup

- [x] 1. Close unit 764 as it stands; no new byte-span work. Join the unit branches into one branch `next-pipeline-chirho`.
  - 2026-12-14: `eb09afc3` is an ancestor of `39eddfc7`. Row 764 is closed as a source milestone. Its timed-out build had no test outcomes. Rows 766, 768 and 773 track fresh checks.
- [x] 2. Move the shared STG lowerer to its own crate, then `frontend_chirho/next_chirho` to `crates/haskelujah-next-chirho`. Exit: the existing next tests pass; the legacy driver is not in the new crate's dependency tree; warm test-build time recorded before and after; Clippy zero on the new crates.
  - 2026-12-14: Before the split, Cargo rebuilt just the driver test target for unit 763 in 2.86 s on a warm external cache at `-j2` (full-next-r2, stderr SHA-256 `48e1af7d84765506768c3c36371f4ff5c12cc07fcc824b99dca362239ff62586`, verified against its receipt). Claude measured 1.3–2.6 s after a one-file edit on a local cache at `-j4` and 10.1 s from cold for the four crates. The settings differ. No speedup ratio follows. See row 766 for test and lint details. The two new crate-level allowances were removed in `ec4511e1`. Row 780 records Clippy and the verification scope.
- [x] 3. Fix the quadratic constraint rescan (worklist of unsolved constraints; no charge for a zonk that changes nothing). Exit: a generated module of 2,000 bindings checks in time linear in its size.
  - 2026-12-14: Claude measured 1,051 / 2,101 / 4,201 / 8,401 wanted examinations for 525 / 1,050 / 2,100 / 4,200 bindings after the repairs in `1c83b9cc`. The 8,400-binding input hit the HIR allocation guard. Details in row 768.
  - 2026-12-04: written (486ffeb5, 3ee0b1e9), not built yet; it waits for a build window. Change from the wording above: zonk charging is unchanged, the work list removes the repeated zonks instead.

## Rung 0: every module has a level

- [x] 4. Embed the whole, unmodified `libraries/ghc-internal` and `libraries/base` of GHC 9.14.1 with licences and one generated hash list. Module list and default extensions from the two `.cabal` files for the target.
  - 2026-12-04, commit 1dde9344 (`crates/haskelujah-bootlib-chirho`, workflow `spec-chirho/workflows-chirho/next-pipeline-chirho/sources-chirho/boot-libraries-chirho.md`): done. The libraries are vendored unmodified with GHC's licence, the five headers GHC's build generated for the target and one SHA-256 list (665 files, 5.3 MB), written by `vendor_chirho.py` from the checked source tarball; 612 of them are embedded in the compiler. A test fails when a byte differs from the list or a file is missing or added. Module lists, the default language and extensions and `ghc-options` come from the cabal files evaluated for the target, and the modules and versions equal what `ghc-pkg` reports for the installed packages.
  - Change from the wording above: three libraries, not two. `ghc-prim` is embedded as well because `base`'s cabal file depends on it. `ghc-internal` is planned with its Haskell bignum backend (`bignum-native`), as step 15 needs; GHC's own build uses GMP.
- [ ] 5. Scoreboard command: table (module, declaration, level, blocker) plus summary with blockers ranked by declarations held back. Blockers are ranked over declaration dependencies, not module imports (R7). Exit: `parsed` and `renamed` numbers for every module.
  - 2026-12-14: First real measurement at `4e5bc1e2` across 533 source entries (509 planned modules and 24 boot files). The CLI counted 15,808 rows. Of these, 4,176 were unread, 10,066 parsed and 1,566 primitive exports typed. No row reached coded. Whole-module waiting still overstates which declarations depend on a refusal. Dependency ranking remains open.
- [x] 6. Preprocessor in Rust with the real GHC 9.14.1 profile: target `aarch64-apple-darwin` as a Rust table (`26-11-25-rung0-inputs-chirho.md` section 2). Exit: every `.hs` module preprocesses; the token stream equals `ghc -E` on every module; every macro the library uses equals the installed GHC's headers.
  - 2026-12-04, commit 3ab6e540 (`crates/haskelujah-cpp-chirho`, workflow now at `spec-chirho/workflows-chirho/next-pipeline-chirho/sources-chirho/preprocessor-chirho.md`): the engine is done and measured. `compare_ghc_chirho.py` over both libraries: 527 modules, 100 use CPP: 99 equal `ghc -E` byte for byte, 1 refused by both at the same line (`Bignum/Backend/Check.hs`, not built under native bignum); 1 skipped because GHC rejects it before preprocessing (`JS/Prim.hs`).
  - 2026-12-04, commits cab471e8, 6ca13d31 and 1dde9344: closed. The profile is embedded and the tests need no GHC. `compare_ghc_chirho.py`, now in the boot library crate, gives GHC every source of the three libraries: 552 sources and 8 control runs. GHC ran its preprocessor on 109: 108 outputs are equal byte for byte and both refuse `Bignum/Backend/Check.hs` at line 26. GHC ran none on 449 and rejected 2 (`JavaScriptFFI`, which this target does not have). `cargo test -p haskelujah-bootlib` reproduces all 560 from the embedded files and the kept answers.
  - How the exit reads now: "every `.hs` module preprocesses" holds for every module a native-bignum build compiles; `Bignum/Backend/Check.hs` is built only with `bignum-check` and stops at its own `#error` in GHC too. Byte equality is stronger than the token stream the exit asks for. The `.hsc` modules are step 6b.
  - Added on the way, because the preprocessor cannot be called correctly without it: the new crate `haskelujah-flags` reads a source's header and applies its flags as GHC does (52 header cases answered by GHC; workflow `sources-chirho/file-header-chirho.md`), and `BootLibraryChirho::ready_chirho` follows GHC's `preprocessPipeline`: the written header decides the run, and the flags a source is compiled with are read from the output. Step 5 starts from that entry.
  - gpt_chirho's review of 3ab6e540 (DM #6995) is folded into cab471e8: forced-include text is kept with its markers, every input of a run is bound in the entry a compiler calls, and a whole run has work, input and output budgets.
  - gpt_chirho's second review, of 1dde9344 (DM #6999), is folded into 39eddfc7. A byte order mark at the start of a file is dropped as GHC and clang drop it: 14 more header cases answered by GHC (66 in all) and one more control, so the comparison now has 552 sources and 10 control runs; GHC ran its preprocessor on 111, 110 outputs are equal byte for byte and both refuse the same one. The bound on output holds for every byte a run writes, the markers of an empty main file and the final line end included. `ready_chirho` refuses a `.hsc` source by its name with an error that names `hsc2hs`, before anything of the file is read, so step 5 can count those modules as blocked without reading them as Haskell.
  - Change from the wording above: the profile is not a hand-written Rust table of macro values. The installed GHC's generated headers are embedded unchanged and read by the preprocessor itself, so a macro cannot drift from the header it came from; the Rust table holds only the definitions GHC passes on clang's command line, plus `BIGNUM_NATIVE`.
- [ ] 6b. `hsc2hs` typing mode in Rust (inputs section 3). Exit: all 32 `.hsc` modules reach `parsed`.
  - 2026-12-14: At `4e5bc1e2` all 26 are visible, with 451 rows parsed and 483 unread. The largest blockers are 232 LINE pragmas and 155 preprocessor line markers. None of the 26 files is entirely parsed.
  - 2026-12-14: Typing mode shipped on `next-pipeline-chirho` at `2dd28f31`. After substituting the 426 measured values, all 26 target outputs equal hsc2hs byte for byte. This still needs the source parser check for those 26. See row 775.
  - 2026-12-14: Of 32 inputs, the selected aarch64 macOS package plans build 26. Keep the other six visible as Windows-only exclusions. Do not count them as parsed on macOS.
- [ ] 7. Work the top parse and rename blockers until rungs 1 and 2 are fully `renamed`. `MagicHash` and unboxed tuple syntax belong here.
  - 2026-12-14: `6a72df18` preserves zero-, one- and many-field unboxed tuples through type syntax. Three GHC parse errors can still appear as clean parser nodes (`x = case of`, `x = (True &&) &&`, `data T = = A`). The current checker declines them later.
- [ ] 8. `typed`: signatures; data, newtype, class and instance heads; synonyms; `hs-boot`; `TYPE rep` kinds; primitive types and primop types, with `GHC.Internal.Prim` and `GHC.Internal.PrimopWrappers` generated from `primops.txt.pp`.
  - 2026-12-14: `fa459b47` and `bad2fc60` resolve the planned wrapper module and check every signature using real primitive headers. The signature test runs separately from the current pragma blocker.
  - 2026-12-14: All 1,566 primitive exports now pass the bounded type checker at `e6b2007a`. The ladder records typed credit only at `4e5bc1e2`. Wrapper declarations still wait on checked pragmas.
  - 2026-12-14: The Next resolver at `fe2a638b` looks up generated names by unit, module and namespace. It exposes wrapper text as ordinary source. The comparison with `ghcPrimExports` covers all 1,566 names. No implementation or type-checking credit follows from lookup.
  - 2026-12-14: `c55c4594` supplies the Rust generator. All 1,491 operations, 67 types and eight wired values matched the GHC 9.14.1 compiler API in the primitive interface comparison (`spec-chirho/workflows-chirho/next-pipeline-chirho/sources-chirho/primitive-interfaces-chirho.md` on `next-pipeline-chirho`). The generated wrapper source matched GHC in all 113,861 bytes. The declaration loader follows in row 779.
- [ ] 9. Type comparison with `ghc --show-iface` for every `typed` export, one shared normalization.
  - 2026-12-14: The GHC 9.14.1 API provides the type of every wrapper exported by the installed interface. The same normalization used for primitives matched all 734 exported schemes, including hidden representations (100,712 bytes). See row 783.
  - 2026-12-14: The primitive interface at `e6b2007a` compares both visible and inferred types with GHC through the installed compiler API. The normalized arena rows match in all 166,339 bytes. Other source modules remain open.
- [ ] 10. Fail-closed rules 1 to 3 at check time, each with a test that fails without the rule. Until step 13b, rule 4 stays a check before the run. Soundness review by the other lane.
- [ ] **Gate rung 0.** Scoreboard for all modules; types equal GHC's; check bucket measured again; report with hours and tokens; merge to `main_chirho`.

## Rung 1: `Types`, `Classes`, `CString`, `Magic`, `Tuple` run from source

- [ ] 11. Core representations; strict unlifted bindings; unboxed values and tuples in the interpreter.
- [ ] 12. Bang patterns; stock deriving of `Eq` and `Ord`, standalone and clause forms.
- [ ] 13. Primop bodies by scoreboard rank.
- [ ] 13b. Rule 4 at run time (R7): a typed trap with its own linkage, and an Unsupported host outcome that comparison checks before output and exit status. Exit: the four controls in the inputs note, section 5 item 5, pass; budget exhaustion keeps its precedence.
- [ ] **Gate rung 1.** The five modules all `coded`; `Eq` and `Ord` programs run from source with the seven `Int` comparison bodies retired; primop batch equals GHC.

## Rung 2: the Haskell 2010 core runs from source (gate G1)

- [ ] 14. `Base`, `Maybe`, `List`, `Char`, `Show`, `Num`, `Real`, `Enum`, `Err` to `coded`, by scoreboard rank.
- [ ] 14b. The exception path (R7): built-in `Typeable` evidence and GHC's type-constructor and module bindings with GHC's fingerprints; `SomeException` with `ExceptionContext`; the `HasCallStack` backtrace; top-level `IORef` constants; `raise#`, `raiseIO#`, `catch#` and masking; `runMainIO`. Exit: `error`, `throwIO` and an uncaught exception give GHC's output.
- [ ] 15. `Bignum.*` with `BIGNUM_NATIVE`; retire the opaque `Integer`, the five `Num Int` bodies, the `Show` formatting bodies and, if unit 764 lands, `returnIO`, `bindIO` and `thenIO`.
- [ ] 16. Delete every hand manifest whose declarations the scoreboard now covers.
- [ ] **Gate G1.** Every exported declaration of rung 2's modules `coded`; 13 of 13 run programs complete with no unsupported stop and equal GHC; the interim list holds only the IO boundary.
