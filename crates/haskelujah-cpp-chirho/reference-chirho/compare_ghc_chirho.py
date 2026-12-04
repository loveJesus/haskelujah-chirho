#!/usr/bin/env python3
# For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)
"""Compares this crate with `ghc -E` on the modules of GHC's ghc-internal and base.

Every `.hs` file under the two libraries' `src` directories that contains the text `CPP`
or `-cpp` (no other file can switch the preprocessor on: neither cabal file does) is given
to GHC 9.14.1 with `-E -v3`, from the library's root and with the preprocessor options its
cabal file adds on this platform (LIBRARIES_CHIRHO). GHC decides whether the module uses
CPP, and prints the clang command it ran. That command's `-I`, `-D`, `-U` and `-include`
words go to this crate's `preprocess_chirho` example, started in the same directory on the
same file. Each module ends in one of these ways:

    equal      both produce the same bytes from the main file's first line on
    refused    clang stops with an error (an `#error` in a module this configuration does
               not build), and the crate stops in the same file at the same line
    different  anything else; the run fails
    skipped    GHC itself rejects the file before preprocessing (a module for another
               backend); listed, not compared

Two things are left out on purpose, and a module that needs either shows up as different:
the file of package version macros GHC writes for each run (`ghc_tmp_*.h`), and any clang
option beyond the ones the crate reproduces (the run stops if GHC passes one).

    compare_ghc_chirho.py --ghc-tree <ghc-9.14.1 source tree> --ours <preprocess_chirho>
        [--ghc <ghc>] [--only <text>] [--keep <directory>] [--jobs <n>]
        [--write-manifest <file>]

`--only` keeps the modules whose path contains the text. `--keep` receives both outputs of
every module that differs. `--write-manifest` writes one line per equal module, the SHA-256
of the output with line-marker paths cut down to file names, then the module's path. It is
written only when no module differs, and lets a test without GHC check the same outputs.

workflow: next-pipeline-chirho/preprocessor-chirho
"""

import argparse as argparse_chirho
import concurrent.futures as futures_chirho
import dataclasses as dataclasses_chirho
import hashlib as hashlib_chirho
import pathlib as pathlib_chirho
import re as re_chirho
import shlex as shlex_chirho
import subprocess as subprocess_chirho
import tempfile as tempfile_chirho

GHC_VERSION_CHIRHO = "9.14.1"

# Library root inside the GHC tree, and the options its cabal file adds on this platform:
# ghc-internal has `include-dirs: include`, and the native bignum backend is the one that
# needs no C library.
LIBRARIES_CHIRHO = [
    ("libraries/ghc-internal", ["-optP-DBIGNUM_NATIVE", "-Iinclude"]),
    ("libraries/base", []),
]

# The clang options the crate reproduces. GHC passing anything else stops the run.
REPRODUCED_OPTIONS_CHIRHO = {
    "-E",
    "-undef",
    "-traditional",
    "-Wno-invalid-pp-token",
    "-Wno-unicode",
    "-Wno-trigraphs",
}

PREPROCESSOR_LINE_CHIRHO = "*** Haskell C pre-processor:"
PREPROCESSOR_FAILED_CHIRHO = "`clang' failed in phase `Haskell C pre-processor'"
PACKAGE_MACROS_CHIRHO = re_chirho.compile(r"ghc_tmp_\d+\.h$")
CLANG_ERROR_CHIRHO = re_chirho.compile(r"^(\S+?):(\d+):\d+: error:", re_chirho.MULTILINE)
GHC_ERROR_CHIRHO = re_chirho.compile(r"^\S+?:\d+:\d+: error:.*\n\s*(.*)$", re_chirho.MULTILINE)
MARKER_CHIRHO = re_chirho.compile(rb'^# (\d+) "(.*)"((?: \d+)*)$')


class StopChirho(Exception):
    """The comparison cannot go on: the reference itself is not what this script expects."""


@dataclasses_chirho.dataclass
class OutcomeChirho:
    label_chirho: str
    # One of: plain (GHC ran no preprocessor), equal, refused, different, skipped.
    kind_chirho: str
    detail_chirho: str = ""


def translate_chirho(clang_command_chirho: str) -> tuple[list[str], str]:
    """Turns the clang command GHC ran into our options and the input file."""
    words_chirho = shlex_chirho.split(clang_command_chirho)
    if not words_chirho or pathlib_chirho.Path(words_chirho[0]).name != "clang":
        raise StopChirho(f"GHC did not run clang: {clang_command_chirho}")
    ours_chirho: list[str] = []
    inputs_chirho: list[str] = []
    position_chirho = 1
    while position_chirho < len(words_chirho):
        word_chirho = words_chirho[position_chirho]
        position_chirho += 1
        if word_chirho in ("-o", "-x", "-include"):
            value_chirho = words_chirho[position_chirho]
            position_chirho += 1
            if word_chirho == "-x" and value_chirho != "assembler-with-cpp":
                raise StopChirho(f"GHC asked clang for the language {value_chirho}")
            if word_chirho == "-include" and not PACKAGE_MACROS_CHIRHO.search(value_chirho):
                ours_chirho += ["-include", value_chirho]
        elif word_chirho.startswith("-include"):
            value_chirho = word_chirho[len("-include") :]
            if not PACKAGE_MACROS_CHIRHO.search(value_chirho):
                ours_chirho += ["-include", value_chirho]
        elif word_chirho[:2] in ("-I", "-D", "-U"):
            ours_chirho.append(word_chirho)
        elif word_chirho in REPRODUCED_OPTIONS_CHIRHO:
            pass
        elif word_chirho.startswith("-"):
            raise StopChirho(f"GHC passed clang an option the crate does not reproduce: {word_chirho}")
        else:
            inputs_chirho.append(word_chirho)
    if len(inputs_chirho) != 1:
        raise StopChirho(f"expected one input file in: {clang_command_chirho}")
    return ours_chirho, inputs_chirho[0]


def body_chirho(output_chirho: bytes, marker_chirho: bytes, what_chirho: str) -> bytes:
    """The output from the main file's first line on."""
    start_chirho = output_chirho.find(marker_chirho)
    if start_chirho < 0:
        raise StopChirho(f"{what_chirho}: no line marker {marker_chirho!r}")
    return output_chirho[start_chirho + len(marker_chirho) :]


def first_difference_chirho(ghc_chirho: bytes, ours_chirho: bytes) -> str:
    ghc_lines_chirho = ghc_chirho.split(b"\n")
    our_lines_chirho = ours_chirho.split(b"\n")
    for index_chirho in range(max(len(ghc_lines_chirho), len(our_lines_chirho))):
        ghc_line_chirho = ghc_lines_chirho[index_chirho] if index_chirho < len(ghc_lines_chirho) else None
        our_line_chirho = our_lines_chirho[index_chirho] if index_chirho < len(our_lines_chirho) else None
        if ghc_line_chirho != our_line_chirho:
            return f"output line {index_chirho + 1}\n    ghc:  {ghc_line_chirho!r}\n    ours: {our_line_chirho!r}"
    return "no differing line"


def portable_hash_chirho(body: bytes) -> str:
    """SHA-256 of a body whose line markers name files without their directories."""

    def cut_chirho(line_chirho: bytes) -> bytes:
        match_chirho = MARKER_CHIRHO.match(line_chirho)
        if not match_chirho:
            return line_chirho
        name_chirho = match_chirho.group(2).rsplit(b"/", 1)[-1]
        return b"# " + match_chirho.group(1) + b' "' + name_chirho + b'"' + match_chirho.group(3)

    return hashlib_chirho.sha256(b"\n".join(cut_chirho(line_chirho) for line_chirho in body.split(b"\n"))).hexdigest()


def compare_module_chirho(
    arguments_chirho: argparse_chirho.Namespace,
    ours_binary_chirho: pathlib_chirho.Path,
    scratch_chirho: pathlib_chirho.Path,
    index_chirho: int,
    root_chirho: pathlib_chirho.Path,
    options_chirho: list[str],
    source_chirho: str,
    label_chirho: str,
) -> OutcomeChirho:
    """Runs GHC and the crate on one module and says how they compare."""
    ghc_output_chirho = scratch_chirho / f"{index_chirho}.hspp"
    ghc_run_chirho = subprocess_chirho.run(
        [arguments_chirho.ghc, "-E", "-v3", *options_chirho, source_chirho, "-o", str(ghc_output_chirho)],
        cwd=root_chirho,
        capture_output=True,
        check=False,
        text=True,
    )
    log_chirho = ghc_run_chirho.stderr.splitlines()
    clang_refused_chirho = PREPROCESSOR_FAILED_CHIRHO in ghc_run_chirho.stderr
    if ghc_run_chirho.returncode != 0 and not clang_refused_chirho:
        reason_chirho = GHC_ERROR_CHIRHO.search(ghc_run_chirho.stderr)
        if PREPROCESSOR_LINE_CHIRHO in log_chirho or not reason_chirho:
            raise StopChirho(f"ghc -E failed on {label_chirho}:\n{ghc_run_chirho.stderr}")
        return OutcomeChirho(label_chirho, "skipped", reason_chirho.group(1).strip())
    if PREPROCESSOR_LINE_CHIRHO not in log_chirho:
        return OutcomeChirho(label_chirho, "plain")
    our_options_chirho, input_chirho = translate_chirho(log_chirho[log_chirho.index(PREPROCESSOR_LINE_CHIRHO) + 1])
    if input_chirho != source_chirho:
        raise StopChirho(f"GHC preprocessed {input_chirho} for {label_chirho}")
    our_run_chirho = subprocess_chirho.run(
        [str(ours_binary_chirho), *our_options_chirho, source_chirho],
        cwd=root_chirho,
        capture_output=True,
        check=False,
    )
    our_message_chirho = our_run_chirho.stderr.decode("utf-8", "replace").strip()
    if clang_refused_chirho:
        place_chirho = CLANG_ERROR_CHIRHO.search(ghc_run_chirho.stderr)
        if not place_chirho:
            raise StopChirho(f"no clang error line for {label_chirho}")
        where_chirho = f"{place_chirho.group(1)}:{place_chirho.group(2)}"
        if our_run_chirho.returncode != 0 and our_message_chirho.startswith(f"preprocess_chirho: {where_chirho}: "):
            return OutcomeChirho(label_chirho, "refused", where_chirho)
        return OutcomeChirho(
            label_chirho, "different", f"clang refuses it at {where_chirho}, ours: {our_message_chirho or 'accepted it'}"
        )
    if our_run_chirho.returncode != 0:
        return OutcomeChirho(label_chirho, "different", f"refused: {our_message_chirho}")
    quoted_chirho = source_chirho.encode("utf-8")
    ghc_body_chirho = body_chirho(ghc_output_chirho.read_bytes(), b'# 1 "' + quoted_chirho + b'" 2\n', f"ghc on {label_chirho}")
    our_body_chirho = body_chirho(our_run_chirho.stdout, b'# 1 "' + quoted_chirho + b'"\n', f"ours on {label_chirho}")
    if our_body_chirho == ghc_body_chirho:
        return OutcomeChirho(label_chirho, "equal", portable_hash_chirho(ghc_body_chirho))
    if arguments_chirho.keep:
        stem_chirho = label_chirho.replace("/", "__")
        (arguments_chirho.keep / f"{stem_chirho}.ghc").write_bytes(ghc_body_chirho)
        (arguments_chirho.keep / f"{stem_chirho}.ours").write_bytes(our_body_chirho)
    return OutcomeChirho(label_chirho, "different", first_difference_chirho(ghc_body_chirho, our_body_chirho))


def main_chirho() -> int:
    parser_chirho = argparse_chirho.ArgumentParser(description=__doc__, formatter_class=argparse_chirho.RawDescriptionHelpFormatter)
    parser_chirho.add_argument("--ghc-tree", required=True, type=pathlib_chirho.Path)
    parser_chirho.add_argument("--ours", required=True, type=pathlib_chirho.Path)
    parser_chirho.add_argument("--ghc", default="ghc")
    parser_chirho.add_argument("--only", default="")
    parser_chirho.add_argument("--keep", type=pathlib_chirho.Path)
    parser_chirho.add_argument("--jobs", type=int, default=4)
    parser_chirho.add_argument("--write-manifest", type=pathlib_chirho.Path)
    arguments_chirho = parser_chirho.parse_args()

    version_chirho = subprocess_chirho.run(
        [arguments_chirho.ghc, "--numeric-version"], capture_output=True, check=True, text=True
    ).stdout.strip()
    if version_chirho != GHC_VERSION_CHIRHO:
        raise SystemExit(f"this comparison is for GHC {GHC_VERSION_CHIRHO}, and {arguments_chirho.ghc} is {version_chirho}")
    ours_binary_chirho = arguments_chirho.ours.resolve()
    if arguments_chirho.keep:
        arguments_chirho.keep.mkdir(parents=True, exist_ok=True)

    modules_chirho = 0
    candidates_chirho = []
    for library_chirho, options_chirho in LIBRARIES_CHIRHO:
        root_chirho = arguments_chirho.ghc_tree / library_chirho
        sources_chirho = sorted((root_chirho / "src").rglob("*.hs"))
        if not sources_chirho:
            raise SystemExit(f"no Haskell sources under {root_chirho / 'src'}")
        for path_chirho in sources_chirho:
            source_chirho = path_chirho.relative_to(root_chirho).as_posix()
            label_chirho = f"{library_chirho}/{source_chirho}"
            if arguments_chirho.only not in label_chirho:
                continue
            modules_chirho += 1
            text_chirho = path_chirho.read_bytes()
            if b"CPP" in text_chirho or b"-cpp" in text_chirho:
                candidates_chirho.append((root_chirho, options_chirho, source_chirho, label_chirho))

    with tempfile_chirho.TemporaryDirectory() as scratch_chirho:
        with futures_chirho.ThreadPoolExecutor(max_workers=arguments_chirho.jobs) as pool_chirho:
            pending_chirho = [
                pool_chirho.submit(
                    compare_module_chirho,
                    arguments_chirho,
                    ours_binary_chirho,
                    pathlib_chirho.Path(scratch_chirho),
                    index_chirho,
                    *candidate_chirho,
                )
                for index_chirho, candidate_chirho in enumerate(candidates_chirho)
            ]
            try:
                outcomes_chirho = [future_chirho.result() for future_chirho in pending_chirho]
            except StopChirho as stop_chirho:
                for future_chirho in pending_chirho:
                    future_chirho.cancel()
                raise SystemExit(str(stop_chirho)) from stop_chirho

    def of_kind_chirho(kind_chirho: str) -> list[OutcomeChirho]:
        return [outcome_chirho for outcome_chirho in outcomes_chirho if outcome_chirho.kind_chirho == kind_chirho]

    equal_chirho, refused_chirho = of_kind_chirho("equal"), of_kind_chirho("refused")
    different_chirho, skipped_chirho = of_kind_chirho("different"), of_kind_chirho("skipped")
    for outcome_chirho in different_chirho:
        print(f"different: {outcome_chirho.label_chirho}: {outcome_chirho.detail_chirho}")
    for outcome_chirho in refused_chirho:
        print(f"refused by both: {outcome_chirho.label_chirho} at {outcome_chirho.detail_chirho}")
    for outcome_chirho in skipped_chirho:
        print(f"skipped, GHC rejects it: {outcome_chirho.label_chirho}: {outcome_chirho.detail_chirho}")
    compared_chirho = len(equal_chirho) + len(refused_chirho) + len(different_chirho)
    print(
        f"GHC {version_chirho}: {modules_chirho} modules, {compared_chirho} use CPP: "
        f"{len(equal_chirho)} equal output, {len(refused_chirho)} refused by both at the same line, "
        f"{len(different_chirho)} different; {len(skipped_chirho)} skipped"
    )
    if compared_chirho == 0:
        raise SystemExit("no module used CPP, so nothing was compared")
    if different_chirho:
        return 1
    if arguments_chirho.write_manifest:
        lines_chirho = [f"{outcome_chirho.detail_chirho}  {outcome_chirho.label_chirho}" for outcome_chirho in equal_chirho]
        arguments_chirho.write_manifest.write_text("\n".join(lines_chirho) + "\n", encoding="utf-8")
    return 0


if __name__ == "__main__":
    raise SystemExit(main_chirho())
