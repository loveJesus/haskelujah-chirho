<!-- For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV) -->

# Check the Next executable against real Haskell sources

Each comparison below has its own scope. The two complete file sets and the original 353-file slice have different denominators.

* `io` checks [the sequencing fixtures](../io-sequencing-chirho/cases-chirho.jsonl) on GHC 9.14.1 or a Next executable. For a normal run compare exit status, exact UTF-8 stdout and empty stderr. For an uncaught exception check the committed stdout, failure status and the compiler's pattern-match diagnostic. Check GHC's refusal codes and Next's structured categories separately. A deliberately unsupported case still represents missing functionality.
* `checks` asks whether each original input changed from the frozen unit 763 `check --pipeline next` run. Keep the original order, per-call limit of 15 seconds, file contents and missing testsuite options. `prior_chirho` is a recorded observation. A change requires inspection against GHC on the original input, even when it looks like an improvement. The test harness's expected actions, flags, isolated ways and setup are separate from this measurement.
* `runs` compares the original six benchmarks and seven examples to their actual GHC output. Preserve source, stdin, no program arguments, exit status, every byte of stdout, and empty stderr. Use the compiler's ordinary interpreter limits. A resource stop stays distinct from a wrong answer or a missing implementation.

```mermaid
flowchart TD
    select_chirho[Choose one manifest and executable] --> pin_chirho[Check original file hashes]
    pin_chirho --> ghc_chirho[GHC version and fresh compile in private temp]
    pin_chirho --> cli_chirho[Next check or run with empty PATH]
    ghc_chirho --> answer_chirho[Check reference outputs or diagnostics]
    cli_chirho --> outcome_chirho[Check exit, structured failure and streams]
    outcome_chirho --> complete_chirho[Verify inputs and executable again]
    answer_chirho --> complete_chirho
    complete_chirho --> review_chirho[Investigate every change and retain blockers]
```

## Reproduce

Run from the repository root with Python 3.11 or newer. Set `NEXT_CHIRHO` to the absolute path of the built executable and `RESULTS_CHIRHO` to a private output directory. The Next checks and runs commands create new JSONL files exclusively.

```sh
compare_chirho=spec-chirho/workflows-chirho/next-pipeline-chirho/reference-chirho/compare_chirho.py
python3 -I -B "$compare_chirho" --ghc-chirho "$(command -v ghc)"
python3 -I -B "$compare_chirho" --ghc-chirho "$(command -v ghc)" --set-chirho runs
python3 -I -B "$compare_chirho" --next-chirho "$NEXT_CHIRHO"
python3 -I -B "$compare_chirho" --next-chirho "$NEXT_CHIRHO" --set-chirho checks --report-chirho "$RESULTS_CHIRHO/checks-chirho.jsonl"
python3 -I -B "$compare_chirho" --ghc-chirho "$(command -v ghc)" --set-chirho checks --report-chirho "$RESULTS_CHIRHO/checks-chirho.jsonl"
python3 -I -B "$compare_chirho" --next-chirho "$NEXT_CHIRHO" --set-chirho runs --report-chirho "$RESULTS_CHIRHO/runs-chirho.jsonl"
```

The reference compile uses `-O0` for sequencing and `-O2` for the original programs. Each case gets an isolated home and temporary directory. Next and the compiled reference programs run with an empty executable search path. GHC compilation needs the installed toolchain. Each invocation runs serially in its own session. The time limit applies to each child independently. The parent collects pipes in memory for these fixed fixtures. This comparison is for trusted, pinned programs.

For `--ghc-chirho --set-chirho checks`, the input report must agree with the pinned inventory on all file names, row order, verdict transitions and totals. Inspect the changed programs before invoking GHC. The script runs `-fno-code` on those originals, using each source's own sibling directory, then checks for a clean success or error diagnostics and a matching refusal status. The test compares classifications. It does not assert equality of diagnostic wording or locations.

For Next checks and runs, only a complete report has a final record containing the executable and manifest digests. A changed verdict or a remaining unsupported case returns 2. A resource failure, runtime exception outside the expected controls or a different answer returns 1. A timeout, signal, malformed diagnostic, changed input or tool failure interrupts the run. Keep any partial file separate. IO returns zero when all **expected** classifications match, including explicit limitations.

## Provenance

The original lists come from the first-slice bucket `8c9551eab2dcfa6f3ed5ffb17e0432ad24c40ca1eb8f04ddbf53b1148671a14b`. The earlier Next executable measured for `prior_chirho` was `4da2aad859c423099268f139e478d2167a3abc399f29760c8de49b9b01df8cab`. This is an unconfigured original-file measurement. It does not supply a compatibility percentage. The original run answers were independently reproduced from the frozen source files on 2026-12-14 with GHC 9.14.1 on aarch64 macOS.

## Measured at the first repaired executable

On December 14, 2026 the CLI built with the repairs from `1c83b9cc` had SHA-256 `9e2a5db408fd4d423e8ca590a26c14c376b556687a28e870b74a66f83dc02477`. The previous measurement script (`c9da3049`) and this tool returned the same classifications on all 353 original sources. Against the recorded unit 763 answers, three checks changed to acceptance (`tc082`, `tc104`, `DfltProb2`) and two to refusal (`tcfail178`, `T26330`). A fresh GHC invocation on each original returned the same verdict, with GHC-83865 on both refusals. The report reader rejected eight altered reports covering missing entries, unknown paths, flag and exit changes, and damaged summary fields.

Of the thirteen original programs, the to-do example produced the reference output. Six programs stopped at numeric patterns, four at Prelude declarations, and two at the five-million-step allowance. The first two categories describe only the first obstacle seen. See the [IO comparison](../io-sequencing-chirho/README-chirho.md) for the separate sequencing tests.

## Both typecheck directories

Run this from the repository root. Use a fresh private results directory. The Next check needs an empty executable search path and the GHC pass needs an installed GHC 9.14.1. The tool sets the per-case environment. Review the selected sources and their imports before the GHC pass, which can run Template Haskell.

```sh
typecheck_chirho=spec-chirho/workflows-chirho/next-pipeline-chirho/reference-chirho/typecheck_chirho.py
python3 -I -B "$typecheck_chirho" --next-chirho "$NEXT_CHIRHO" --report-chirho "$RESULTS_CHIRHO/next-chirho.jsonl"
# Inspect the completed report even when its exit status signals differences.
python3 -I -B "$typecheck_chirho" --ghc-chirho "$GHC_CHIRHO" --input-chirho "$RESULTS_CHIRHO/next-chirho.jsonl" --report-chirho "$RESULTS_CHIRHO/ghc-chirho.jsonl"
```

```mermaid
flowchart TD
    inventory_chirho[Verify both source inventories and boot companions] --> next_chirho[Each original file through Next]
    next_chirho --> capture_chirho[Keep both streams and classified status]
    capture_chirho --> validation_chirho[Check inputs again and close report]
    validation_chirho --> select_chirho[Reclassify all rows and check completeness]
    select_chirho --> reference_chirho[GHC on each definite answer]
    select_chirho --> limits_chirho[Unsupported and resource stops stay separate]
    reference_chirho --> comparison_chirho[Compare outcomes and inspect errors]
```

The input sets are recursive and pinned by name and SHA-256. The 26 boot files are dependencies. Only the 1,705 `.hs` files count as main inputs. The CLI checks one file at a time with a 15-second limit. Exit 1 flags a result opposite the folder label or a resource stop. Exit 2 flags remaining unsupported inputs alone. Missing footers mean the pass did not complete. For reference checks the same original-file invocation as the smaller comparison uses a 30-second limit and a private output directory. This comparison keeps warnings separately from actual errors. Any unknown status or opposite answer fails the comparison. Neither pass applies `all.T` options.

### December 14 at `4fb8ced9`

The debug CLI built from the identical tree at `337c4110` has SHA-256 `142592d47a9ce26aae7019359e05a82d22bbfc2d659c518656e5da4da09deb0a`. Every input name and content digest matched the retained November 6 inventories. The boot companions were verified after this first pass. Subsequent runs pin them on both sides.

| Directory | Accepted | Refused | Unsupported | Other |
|---|---:|---:|---:|---:|
| should_compile | 76 | 22 | 840 | 0 |
| should_fail | 5 | 87 | 675 | 0 |

The [190 definite answers](dec14-typecheck-chirho.tsv) include 80 mutual accepts and 87 mutual refusals. Agreement is only on whether the file compiles. GHC accepted 22 that Next refused. Next accepted one that GHC refused. Both comparison commands returned 1. The Next report hash was `3a3238a21d375385b3e7954199bbefab3092480978a0a5a4f4db0ca5c5d809dc`. The GHC report hash was `da013833b1372054d2b9007d56671dc62de1c871845d9e93b50c4636d1a66e33`.

* GHC reported GHC-65507 in `T16275B.hs-boot`. Next only read the empty module implementation. GHC accepted the four other helpers that Next accepted in the failure directory.
* Of the 22 definite refusals on files GHC accepts, two lost source text and 20 stopped at parser recovery. One of those, `tcfail105`, is marked `compile` in the failure directory's own `all.T`.
* Both compilers refused `T25180` for different reasons. GHC reports typed holes under these options. The actual test defers type errors. Next reported recovery.
* Unsupported inputs are absent from the answer table. Their largest first blockers included 484 missing source producers, 463 unsupported extension profiles and 289 pragmas that Next could not yet check.
