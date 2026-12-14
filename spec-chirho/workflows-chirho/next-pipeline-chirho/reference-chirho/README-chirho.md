<!-- For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV) -->

# Check the Next executable against real Haskell sources

The files here describe three separate questions. A scoped answer to one cannot answer the other two.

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
