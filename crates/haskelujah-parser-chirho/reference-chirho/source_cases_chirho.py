#!/usr/bin/env python3
# For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)
"""Asks GHC 9.14.1 how it reads each source of the case tables beside this script.

    source_cases_chirho.py [--ghc ghc] [--write] [<cases.tsv> ...]

With no table named, every `*-cases-chirho.tsv` here is taken. A table has one case a
line: GHC's answer, the place of GHC's first error, the case's name and its source, with
tabs between them. In the place and the source `\\n`, `\\r`, `\\t` and `\\\\` stand for a line
feed, a carriage return, a tab and a backslash, so that every byte of a case can be seen.

Each case is run through `ghc -fno-code`. The answer is `ok`, or the first kind of error
GHC reports: `lexical`, `parse`, or `other` for an error of a later stage. The place is the
file and line of that error as GHC names them, `file:line`, and `-` where there is none;
a case's own file is named `CaseChirho.hs`. With `--write` the answers are written into
the tables. Without it the script fails when a table differs from what GHC says now.

workflow: next-pipeline-chirho/sources-chirho/line-markers-chirho
"""

import argparse as argparse_chirho
import pathlib as pathlib_chirho
import re as re_chirho
import subprocess as subprocess_chirho
import sys as sys_chirho
import tempfile as tempfile_chirho

GHC_VERSION_CHIRHO = "9.14.1"
HERE_CHIRHO = pathlib_chirho.Path(__file__).resolve().parent
ESCAPES_CHIRHO = {"n": "\n", "r": "\r", "t": "\t", "\\": "\\"}
PLACE_CHIRHO = re_chirho.compile(r"^(.*):(\d+):\d+(?:-\d+)?: error", re_chirho.MULTILINE)


def written_chirho(text_chirho: str) -> str:
    """A text as a column of a table holds it."""
    return (
        text_chirho.replace("\\", "\\\\")
        .replace("\n", "\\n")
        .replace("\r", "\\r")
        .replace("\t", "\\t")
    )


def source_chirho(written_chirho: str) -> str:
    """The bytes a case's third column stands for."""
    text_chirho = []
    characters_chirho = iter(written_chirho)
    for character_chirho in characters_chirho:
        if character_chirho == "\\":
            text_chirho.append(ESCAPES_CHIRHO[next(characters_chirho)])
        else:
            text_chirho.append(character_chirho)
    return "".join(text_chirho)


def answer_chirho(
    ghc_chirho: str, directory_chirho: pathlib_chirho.Path, text_chirho: str
) -> tuple[str, str]:
    """What GHC does with one case, and where it reports its first error."""
    case_chirho = directory_chirho / "CaseChirho.hs"
    case_chirho.write_bytes(text_chirho.encode("utf-8"))
    run_chirho = subprocess_chirho.run(
        [ghc_chirho, "-fno-code", "-v0", case_chirho.name],
        cwd=directory_chirho,
        capture_output=True,
        text=True,
        check=False,
    )
    if run_chirho.returncode == 0:
        return "ok", "-"
    found_chirho = PLACE_CHIRHO.search(run_chirho.stderr)
    place_chirho = (
        written_chirho(f"{found_chirho.group(1)}:{found_chirho.group(2)}") if found_chirho else "-"
    )
    if "lexical error" in run_chirho.stderr:
        return "lexical", place_chirho
    if "parse error" in run_chirho.stderr:
        return "parse", place_chirho
    return "other", place_chirho


def main_chirho() -> int:
    parser_chirho = argparse_chirho.ArgumentParser(description=__doc__.splitlines()[0])
    parser_chirho.add_argument("--ghc", default="ghc")
    parser_chirho.add_argument("--write", action="store_true")
    parser_chirho.add_argument("tables", nargs="*", type=pathlib_chirho.Path)
    arguments_chirho = parser_chirho.parse_args()

    version_chirho = subprocess_chirho.run(
        [arguments_chirho.ghc, "--numeric-version"], capture_output=True, text=True, check=True
    ).stdout.strip()
    if version_chirho != GHC_VERSION_CHIRHO:
        print(f"{arguments_chirho.ghc} is GHC {version_chirho}, not {GHC_VERSION_CHIRHO}")
        return 1

    tables_chirho = arguments_chirho.tables or sorted(HERE_CHIRHO.glob("*-cases-chirho.tsv"))
    differing_chirho = 0
    with tempfile_chirho.TemporaryDirectory() as directory_chirho:
        for table_chirho in tables_chirho:
            kept_chirho = table_chirho.read_text(encoding="utf-8")
            lines_chirho = []
            for line_chirho in kept_chirho.splitlines():
                _, _, name_chirho, source_text_chirho = line_chirho.split("\t")
                said_chirho, place_chirho = answer_chirho(
                    arguments_chirho.ghc,
                    pathlib_chirho.Path(directory_chirho),
                    source_chirho(source_text_chirho),
                )
                lines_chirho.append(f"{said_chirho}\t{place_chirho}\t{name_chirho}\t{source_text_chirho}\n")
            text_chirho = "".join(lines_chirho)
            counts_chirho = {
                kind_chirho: sum(line_chirho.startswith(kind_chirho + "\t") for line_chirho in lines_chirho)
                for kind_chirho in ("ok", "lexical", "parse", "other")
            }
            print(f"GHC {version_chirho}: {table_chirho.name}: {len(lines_chirho)} cases: {counts_chirho}")
            if arguments_chirho.write:
                table_chirho.write_text(text_chirho, encoding="utf-8")
            elif kept_chirho != text_chirho:
                print(f"{table_chirho.name} is not what GHC says now; run with --write and look at the change")
                differing_chirho += 1
    return 1 if differing_chirho else 0


if __name__ == "__main__":
    sys_chirho.exit(main_chirho())
