#!/usr/bin/env python3
# For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)
"""Writes what GHC 9.14.1's parser says of the sources our parser is tested with.

    ghc_trees_chirho.py --ghc-source <ghc-9.14.1> [--ghc ghc] [--check]

`<ghc-9.14.1>` is GHC's source tree. Three files beside this script are written, or with
`--check` compared with what GHC says now:

- `files-9.14.1-chirho.tsv`: the Haskell files of this repository that come from GHC, its
  tests in `ghc-tests-chirho/` and its libraries in haskelujah-bootlib's `vendor-chirho/`;
- `sources-9.14.1-chirho.tsv`: tests of GHC's for syntax that those have little of. Their
  text is in the table, with `\\n`, `\\t`, `\\r`, `\\\\` and `\\xff` for what a line cannot hold;
- `grammar-9.14.1-chirho.y`: the tokens and productions of `compiler/GHC/Parser.y`.

A table begins with a line of extensions. Its rows have the file, the extensions that are on
(`+`) or off (`-`) beside those, and GHC's answer as `ParsedTreesChirho.hs` writes it. Files
that GHC gives to a preprocessor first are left out.

workflow: next-pipeline-chirho/front-end-chirho/parse-chirho (comparing with GHC)
"""

import argparse as argparse_chirho
import collections as collections_chirho
import concurrent.futures as futures_chirho
import pathlib as pathlib_chirho
import re as re_chirho
import subprocess as subprocess_chirho
import sys as sys_chirho
import tempfile as tempfile_chirho

GHC_VERSION_CHIRHO = "9.14.1"
HERE_CHIRHO = pathlib_chirho.Path(__file__).resolve().parent
REPOSITORY_CHIRHO = HERE_CHIRHO.parents[3]
PROCESSES_CHIRHO = 6

REPOSITORY_FOLDERS_CHIRHO = (
    "ghc-tests-chirho/layout-chirho",
    "ghc-tests-chirho/module-chirho",
    "ghc-tests-chirho/parser-chirho",
    "ghc-tests-chirho/rename-chirho",
    "ghc-tests-chirho/typecheck-chirho",
    "crates/haskelujah-bootlib-chirho/vendor-chirho/ghc-9.14.1/libraries",
)
TEST_FOLDERS_CHIRHO = (
    "annotations", "arrows", "ffi/should_compile", "linear", "mdo", "overloadedrecflds",
    "patsyn", "printer", "quasiquotation", "rebindable", "roles", "th", "unboxedsums", "vdq-rta",
)  # fmt: skip


def answers_chirho(program_chirho, libdir_chirho, root_chirho, files_chirho, directory_chirho):
    """GHC's answer for each file: `(file, extensions, answer)`, without those it skipped."""

    def part_chirho(number_chirho):
        copies_chirho = directory_chirho / f"copies-{number_chirho}"
        copies_chirho.mkdir(exist_ok=True)
        run_chirho = subprocess_chirho.run(
            [program_chirho, libdir_chirho, "sources", copies_chirho],
            input="\n".join(files_chirho[number_chirho::PROCESSES_CHIRHO]),
            cwd=root_chirho,
            capture_output=True,
            encoding="utf-8",
            check=True,
        )
        return [line_chirho.split("\t") for line_chirho in run_chirho.stdout.splitlines()]

    with futures_chirho.ThreadPoolExecutor(PROCESSES_CHIRHO) as pool_chirho:
        parts_chirho = pool_chirho.map(part_chirho, range(PROCESSES_CHIRHO))
        rows_chirho = [row_chirho for part_chirho in parts_chirho for row_chirho in part_chirho]
    return sorted(
        (file_chirho, words_chirho.split(), answer_chirho)
        for file_chirho, read_chirho, words_chirho, answer_chirho in rows_chirho
        if read_chirho == file_chirho and not answer_chirho.startswith("skipped")
    )


def table_chirho(rows_chirho, text_chirho=None):
    """A table, its first line the extensions that most of the rows have."""
    counts_chirho = collections_chirho.Counter(
        word_chirho for _, words_chirho, _ in rows_chirho for word_chirho in words_chirho
    )
    base_chirho = [
        word_chirho
        for word_chirho, count_chirho in counts_chirho.items()
        if 2 * count_chirho > len(rows_chirho)
    ]
    lines_chirho = [" ".join(base_chirho)]
    for file_chirho, words_chirho, answer_chirho in rows_chirho:
        changes_chirho = ["+" + w_chirho for w_chirho in words_chirho if w_chirho not in base_chirho]
        changes_chirho += ["-" + w_chirho for w_chirho in base_chirho if w_chirho not in words_chirho]
        fields_chirho = [file_chirho, " ".join(changes_chirho), answer_chirho]
        if text_chirho:
            fields_chirho.append(text_chirho(file_chirho))
        lines_chirho.append("\t".join(fields_chirho))
    return "\n".join(lines_chirho) + "\n"


def escaped_chirho(bytes_chirho):
    """A source on one line of text."""

    def character_chirho(character_chirho):
        short_chirho = {"\n": "\\n", "\t": "\\t", "\r": "\\r", "\\": "\\\\"}
        if character_chirho in short_chirho:
            return short_chirho[character_chirho]
        if character_chirho < " " or character_chirho in "\x7f\x85\u2028\u2029\ufeff" or "\ud800" <= character_chirho <= "\udfff":
            encoded_chirho = character_chirho.encode("utf-8", "surrogateescape")
            return "".join(f"\\x{byte_chirho:02x}" for byte_chirho in encoded_chirho)
        return character_chirho

    return "".join(map(character_chirho, bytes_chirho.decode("utf-8", "surrogateescape")))


def haskell_files_chirho(root_chirho, folders_chirho):
    return sorted(
        path_chirho.relative_to(root_chirho).as_posix()
        for folder_chirho in folders_chirho
        for path_chirho in (root_chirho / folder_chirho).rglob("*.hs")
    )


# GHC's grammar without its actions.

GRAMMAR_HEADER_CHIRHO = [
    "-- For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)",
    "",
    f"-- The tokens and productions of GHC {GHC_VERSION_CHIRHO}'s `compiler/GHC/Parser.y`, without its actions.",
    "-- `ghc_trees_chirho.py` writes this file.",
    "",
]


def comment_end_chirho(text_chirho, at_chirho):
    """Past a comment that begins here, or None."""
    if text_chirho.startswith("{-", at_chirho):
        depth_chirho = 0
        while True:
            if text_chirho.startswith("{-", at_chirho):
                depth_chirho, at_chirho = depth_chirho + 1, at_chirho + 2
            elif text_chirho.startswith("-}", at_chirho):
                depth_chirho, at_chirho = depth_chirho - 1, at_chirho + 2
                if depth_chirho == 0:
                    return at_chirho
            else:
                at_chirho += 1
    if text_chirho.startswith("--", at_chirho):
        return text_chirho.index("\n", at_chirho)
    return None


def action_end_chirho(text_chirho, at_chirho):
    """Past the braces that open here, and the Haskell between them."""
    literal_chirho = re_chirho.compile(r'"(?:\\.|[^"\\])*"|\'(?:\\.[^\']*|[^\\\'])\'|[!#$%&*+./<=>?@\\^|~:-]+')
    depth_chirho = 0
    while True:
        end_chirho = comment_end_chirho(text_chirho, at_chirho)
        if end_chirho:
            at_chirho = end_chirho
            continue
        found_chirho = literal_chirho.match(text_chirho, at_chirho)
        if found_chirho:
            at_chirho = found_chirho.end()
            continue
        depth_chirho += {"{": 1, "}": -1}.get(text_chirho[at_chirho], 0)
        at_chirho += 1
        if depth_chirho == 0:
            return at_chirho


def without_actions_chirho(text_chirho):
    """The text with `{}` for every action, type and pattern, and without comments."""
    parts_chirho = []
    at_chirho = 0
    while at_chirho < len(text_chirho):
        end_chirho = comment_end_chirho(text_chirho, at_chirho)
        quoted_chirho = re_chirho.compile(r"'(?:\\.|[^\\'])+'").match(text_chirho, at_chirho)
        if end_chirho:
            at_chirho = end_chirho
        elif quoted_chirho:
            parts_chirho.append(quoted_chirho.group())
            at_chirho = quoted_chirho.end()
        elif text_chirho[at_chirho] == "{":
            parts_chirho.append("{}")
            at_chirho = action_end_chirho(text_chirho, at_chirho)
        else:
            parts_chirho.append(text_chirho[at_chirho])
            at_chirho += 1
    return "".join(parts_chirho)


def grammar_chirho(text_chirho):
    """GHC's `Parser.y` as our generator reads grammars, with no type but `()`."""
    declared_chirho, rules_chirho = text_chirho[text_chirho.index("%expect") :].split("\n%%\n", 1)
    starts_chirho = re_chirho.findall(
        r"^%(name|partial)\s+\w+\s+(\w+)", declared_chirho, re_chirho.MULTILINE
    )
    lines_chirho = GRAMMAR_HEADER_CHIRHO + [
        f"%{'start' if kind_chirho == 'name' else kind_chirho} {name_chirho}"
        for kind_chirho, name_chirho in starts_chirho
    ]
    tokens_chirho = declared_chirho[declared_chirho.index("%token") + len("%token") :]
    tokens_chirho = without_actions_chirho(tokens_chirho[: tokens_chirho.index("%monad")])
    for name_chirho in re_chirho.findall(r"('[^']+'|\w+)\s*\{\}", tokens_chirho):
        lines_chirho.append(f"%token {name_chirho} {{}}")
    # After the rules comes Haskell in braces, at the start of a line.
    rules_chirho = without_actions_chirho(rules_chirho[: rules_chirho.index("\n{\n")])
    words_chirho = re_chirho.findall(r"'(?:\\.|[^\\'])+'|%?\w+|::|\{\}|[:|(),]", rules_chirho)
    # A rule begins with `name :`, `name :: {} :` or `name :: {} name :`.
    rules_chirho = re_chirho.sub(
        r" ?(\w+(?: \( [^()]* \))?) (?::: \{\} (?:\1 )?)?:(?= )",
        lambda found_chirho: f"\n{found_chirho[1]} :: {{()}}\n  :",
        " ".join(words_chirho),
    )
    return "\n".join(lines_chirho) + rules_chirho.replace(" | ", "\n  | ") + "\n"


def main_chirho() -> int:
    parser_chirho = argparse_chirho.ArgumentParser(description=__doc__.splitlines()[0])
    parser_chirho.add_argument("--ghc-source", type=pathlib_chirho.Path, required=True)
    parser_chirho.add_argument("--ghc", default="ghc")
    parser_chirho.add_argument("--check", action="store_true")
    arguments_chirho = parser_chirho.parse_args()

    def ghc_says_chirho(option_chirho):
        command_chirho = [arguments_chirho.ghc, option_chirho]
        return subprocess_chirho.run(command_chirho, capture_output=True, text=True, check=True).stdout.strip()

    version_chirho = ghc_says_chirho("--numeric-version")
    if version_chirho != GHC_VERSION_CHIRHO:
        print(f"{arguments_chirho.ghc} is GHC {version_chirho}, not {GHC_VERSION_CHIRHO}")
        return 1
    source_chirho = arguments_chirho.ghc_source.resolve()
    tests_chirho = source_chirho / "testsuite/tests"
    grammars_chirho = [source_chirho / "compiler/GHC" / name_chirho for name_chirho in ("Parser.y.source", "Parser.y")]
    grammar_path_chirho = next(path_chirho for path_chirho in grammars_chirho if path_chirho.exists())

    with tempfile_chirho.TemporaryDirectory() as directory_chirho:
        directory_chirho = pathlib_chirho.Path(directory_chirho)
        program_chirho = directory_chirho / "ParsedTreesChirho"
        subprocess_chirho.run(
            [arguments_chirho.ghc, "-v0", "-O", "-package", "ghc", "-package", "ghc-boot-th",
             "-outputdir", directory_chirho / "objects", "-o", program_chirho,
             HERE_CHIRHO / "ParsedTreesChirho.hs"],
            check=True,
        )  # fmt: skip
        libdir_chirho = ghc_says_chirho("--print-libdir")

        def rows_chirho(root_chirho, folders_chirho):
            files_chirho = haskell_files_chirho(root_chirho, folders_chirho)
            return answers_chirho(program_chirho, libdir_chirho, root_chirho, files_chirho, directory_chirho)

        written_chirho = {
            "files-9.14.1-chirho.tsv": table_chirho(rows_chirho(REPOSITORY_CHIRHO, REPOSITORY_FOLDERS_CHIRHO)),
            "sources-9.14.1-chirho.tsv": table_chirho(
                rows_chirho(tests_chirho, TEST_FOLDERS_CHIRHO),
                lambda file_chirho: escaped_chirho((tests_chirho / file_chirho).read_bytes()),
            ),
            "grammar-9.14.1-chirho.y": grammar_chirho(grammar_path_chirho.read_text(encoding="utf-8")),
        }

    differing_chirho = 0
    for name_chirho, text_chirho in written_chirho.items():
        path_chirho = HERE_CHIRHO / name_chirho
        same_chirho = path_chirho.exists() and path_chirho.read_bytes() == text_chirho.encode("utf-8")
        said_chirho = "the same" if same_chirho else "different" if arguments_chirho.check else "written"
        print(f"{name_chirho}: {text_chirho.count(chr(10))} lines, {said_chirho}")
        if not same_chirho:
            differing_chirho += 1
            if not arguments_chirho.check:
                path_chirho.write_text(text_chirho, encoding="utf-8")
    return 1 if arguments_chirho.check and differing_chirho else 0


if __name__ == "__main__":
    sys_chirho.exit(main_chirho())
