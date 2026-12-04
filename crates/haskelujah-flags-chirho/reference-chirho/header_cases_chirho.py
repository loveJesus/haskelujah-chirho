#!/usr/bin/env python3
# For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)
"""Asks GHC 9.14.1 how it reads the header of each source under `header-cases-chirho/`.

    header_cases_chirho.py [--ghc ghc] [--write]

Each case is run through `ghc -E`. GHC either stops with an error, or it runs the C
preprocessor, or it does not: `error`, `cpp` or `plain`. With `--write` the answers go to
`ghc-header-cases-9.14.1-chirho.txt`, one `ANSWER DIRECTORY/NAME` line a case. Without it the script
fails when that file differs from what GHC says now.

workflow: next-pipeline-chirho/sources-chirho/file-header-chirho
"""

import argparse as argparse_chirho
import pathlib as pathlib_chirho
import subprocess as subprocess_chirho
import sys as sys_chirho
import tempfile as tempfile_chirho

GHC_VERSION_CHIRHO = "9.14.1"
REFERENCE_CHIRHO = pathlib_chirho.Path(__file__).resolve().parent
CASES_CHIRHO = REFERENCE_CHIRHO / "header-cases-chirho"
ANSWERS_CHIRHO = REFERENCE_CHIRHO / f"ghc-header-cases-{GHC_VERSION_CHIRHO}-chirho.txt"


def answer_chirho(ghc_chirho: str, case_chirho: pathlib_chirho.Path, output_chirho: str) -> str:
    """What GHC does with one case. `-v3` makes it print the preprocessor's command."""
    run_chirho = subprocess_chirho.run(
        [ghc_chirho, "-E", "-v3", "-hide-all-packages", case_chirho.name, "-o", output_chirho],
        cwd=case_chirho.parent,
        capture_output=True,
        text=True,
        check=False,
    )
    # The preprocessor can fail on a case; the header was read all the same.
    if "assembler-with-cpp" in run_chirho.stderr:
        return "cpp"
    return "plain" if run_chirho.returncode == 0 else "error"


def main_chirho() -> int:
    parser_chirho = argparse_chirho.ArgumentParser(description=__doc__.splitlines()[0])
    parser_chirho.add_argument("--ghc", default="ghc")
    parser_chirho.add_argument("--write", action="store_true")
    arguments_chirho = parser_chirho.parse_args()

    version_chirho = subprocess_chirho.run(
        [arguments_chirho.ghc, "--numeric-version"], capture_output=True, text=True, check=True
    ).stdout.strip()
    if version_chirho != GHC_VERSION_CHIRHO:
        print(f"{arguments_chirho.ghc} is GHC {version_chirho}, not {GHC_VERSION_CHIRHO}")
        return 1

    cases_chirho = sorted(CASES_CHIRHO.glob("*/*.hs"))
    with tempfile_chirho.TemporaryDirectory() as directory_chirho:
        output_chirho = str(pathlib_chirho.Path(directory_chirho) / "out-chirho.hs")
        lines_chirho = [
            f"{answer_chirho(arguments_chirho.ghc, case_chirho, output_chirho)} "
            f"{case_chirho.relative_to(CASES_CHIRHO).as_posix()}\n"
            for case_chirho in cases_chirho
        ]
    text_chirho = "".join(lines_chirho)
    counts_chirho = {
        kind_chirho: sum(line_chirho.startswith(kind_chirho + " ") for line_chirho in lines_chirho)
        for kind_chirho in ("cpp", "plain", "error")
    }
    print(f"GHC {version_chirho}: {len(lines_chirho)} header cases: {counts_chirho}")
    if arguments_chirho.write:
        ANSWERS_CHIRHO.write_text(text_chirho, encoding="utf-8")
        return 0
    if not ANSWERS_CHIRHO.is_file() or ANSWERS_CHIRHO.read_text(encoding="utf-8") != text_chirho:
        print(f"{ANSWERS_CHIRHO.name} is not what GHC says now; run with --write and look at the change")
        return 1
    return 0


if __name__ == "__main__":
    sys_chirho.exit(main_chirho())
