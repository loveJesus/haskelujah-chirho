#!/usr/bin/env python3
# For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)
"""Measures the preprocessor against `ghc -E` on the vendored libraries, and keeps what the
tests without GHC compare with.

Every `.hs` and `.hs-boot` file of the vendored ghc-internal, ghc-prim and base is given
to GHC 9.14.1 with `-E`, from its library's directory, the way a build of that library
gives it: only the packages its cabal file depends on are visible, and its cabal file's
preprocessor options and include directories are passed (CONTEXTS_CHIRHO).
The control sources in `controls-chirho/` are given to GHC the same way, once as a source
of ghc-internal and once as a source of base.

GHC decides whether a source uses CPP, prints the clang command it runs and keeps the file
of package version macros it wrote. The `haskelujah-cpp` example `preprocess_chirho` is then
started in the same directory on the same file with the inputs GHC had: the `-I`
directories, `ghcversion.h`, the name of the macro file, the packages, and whether the
source's own `OPTIONS_GHC` made GHC ignore assertions. A source ends in one of these ways:

    equal      the whole output is the same bytes as GHC's, and the package macros the
               example wrote are the ones in GHC's file
    refused    clang stops with an error (an `#error` in a module this configuration does
               not build), and the example stops in the same file at the same line
    different  anything else; the run fails
    plain      GHC runs no preprocessor on it: its header does not turn the extension on
    skipped    GHC itself rejects the file before preprocessing (a module for another
               backend); listed, not compared

    compare_ghc_chirho.py --ours <preprocess_chirho> [--ghc ghc] [--ghc-pkg ghc-pkg]
        [--only <text>] [--keep <directory>] [--jobs <n>] [--write]

Three things are kept beside this script, with every path GHC's installation gave cut down
to a file name, so that they hold nothing of this machine:

    ghc-cpp-9.14.1-aarch64-darwin-chirho.txt     what GHC did with each source
    ghc-pkg-9.14.1-aarch64-darwin-chirho.txt     the installed packages' versions and modules
    controls-chirho/expected-chirho/NAME.PACKAGE.expected
                                                 GHC's output for each control

A line of the first file is an outcome, the source, and what the outcome needs:

    equal LABEL SHA-256       of GHC's whole output, with the paths cut down as said
    refused LABEL FILE:LINE   where clang stopped
    plain LABEL
    skipped LABEL REASON

`ignore-asserts` ends an equal or a refused line when GHC defined
`__GLASGOW_HASKELL_ASSERTS_IGNORED__` for that source.

Without `--write` the run fails when one of them is not what GHC gives now. With `--write`
they are written, and only if no source differs. `--only` keeps the sources whose path
contains the text, and then nothing is checked or written beyond the comparison itself.
`--keep` receives both outputs of every source that differs.

workflow: next-pipeline-chirho/sources-chirho/boot-libraries-chirho
"""

import argparse as argparse_chirho
import concurrent.futures as futures_chirho
import dataclasses as dataclasses_chirho
import hashlib as hashlib_chirho
import os as os_chirho
import pathlib as pathlib_chirho
import re as re_chirho
import shlex as shlex_chirho
import subprocess as subprocess_chirho
import tempfile as tempfile_chirho

GHC_VERSION_CHIRHO = "9.14.1"
TARGET_CHIRHO = "aarch64-apple-darwin"

CRATE_CHIRHO = pathlib_chirho.Path(__file__).resolve().parent.parent
LIBRARIES_CHIRHO = CRATE_CHIRHO / "vendor-chirho" / f"ghc-{GHC_VERSION_CHIRHO}" / "libraries"
REFERENCE_CHIRHO = CRATE_CHIRHO / "reference-chirho"
CONTROLS_CHIRHO = REFERENCE_CHIRHO / "controls-chirho"
EXPECTED_CHIRHO = CONTROLS_CHIRHO / "expected-chirho"
MANIFEST_CHIRHO = REFERENCE_CHIRHO / f"ghc-cpp-{GHC_VERSION_CHIRHO}-aarch64-darwin-chirho.txt"
PACKAGES_CHIRHO = REFERENCE_CHIRHO / f"ghc-pkg-{GHC_VERSION_CHIRHO}-aarch64-darwin-chirho.txt"


@dataclasses_chirho.dataclass(frozen=True)
class ContextChirho:
    """How a build gives a library's sources to GHC, from the library's cabal file."""

    # `build-depends`: the only packages a source of the library sees.
    packages_chirho: tuple[str, ...]
    # `cpp-options`, for this compiler's choice of flags.
    cpp_options_chirho: tuple[str, ...] = ()
    # `include-dirs`.
    include_dirs_chirho: tuple[str, ...] = ()
    # The installed package whose include directory holds the headers that the library's
    # own build generates into its build directory.
    generated_chirho: str | None = None
    # `hs-source-dirs`.
    source_dir_chirho: str = "src"


CONTEXTS_CHIRHO = {
    "ghc-internal": ContextChirho(("rts",), ("-DBIGNUM_NATIVE",), ("include",), "ghc-internal"),
    "ghc-prim": ContextChirho(("ghc-internal",), source_dir_chirho="."),
    "base": ContextChirho(("ghc-internal", "ghc-prim")),
}
# The libraries each control is preprocessed as a source of.
CONTROL_CONTEXTS_CHIRHO = ("ghc-internal", "base")
# The packages whose installed versions and modules are kept.
RECORDED_PACKAGES_CHIRHO = ("rts", "ghc-internal", "ghc-prim", "base")

# The clang options the example reproduces. GHC passing anything else stops the run.
REPRODUCED_OPTIONS_CHIRHO = {
    "-E",
    "-undef",
    "-traditional",
    "-Wno-invalid-pp-token",
    "-Wno-unicode",
    "-Wno-trigraphs",
}
# What GHC defines for a source it compiles with `-fignore-asserts`, which `-O` turns on. A
# source can ask for either in its own `OPTIONS_GHC`.
ASSERTS_WORD_CHIRHO = "-D__GLASGOW_HASKELL_ASSERTS_IGNORED__"
# The `-D` and `-U` words GHC itself adds on this target, in its order, with the word above
# where it goes when it is there. The example works
# them out for itself; a GHC that passes other words is not the one it follows.
GHC_MACRO_WORDS_CHIRHO = [
    "-Ddarwin_BUILD_OS",
    "-Daarch64_BUILD_ARCH",
    "-Ddarwin_HOST_OS",
    "-Daarch64_HOST_ARCH",
    "-D__GLASGOW_HASKELL_TH__",
    ASSERTS_WORD_CHIRHO,
    "-U__PIC__",
    "-D__PIC__",
    "-D__FMA__",
    "-D__IO_MANAGER_MIO__=1",
]

PREPROCESSOR_LINE_CHIRHO = "*** Haskell C pre-processor:"
PREPROCESSOR_FAILED_CHIRHO = "`clang' failed in phase `Haskell C pre-processor'"
PACKAGE_MACROS_CHIRHO = re_chirho.compile(r"ghc_tmp_\d+\.h$")
PACKAGE_MACROS_NAME_CHIRHO = "<package macros>"
CLANG_ERROR_CHIRHO = re_chirho.compile(r"^(\S+?):(\d+):\d+: error:", re_chirho.MULTILINE)
GHC_ERROR_CHIRHO = re_chirho.compile(r"^\S+?:\d+:\d+: error:.*\n\s*(.*)$", re_chirho.MULTILINE)
MARKER_CHIRHO = re_chirho.compile(rb'^# (\d+) "(.*)"((?: \d+)*)$')


class StopChirho(Exception):
    """The comparison cannot go on: the reference itself is not what this script expects."""


@dataclasses_chirho.dataclass(frozen=True)
class InputChirho:
    """One source and how it is given to GHC."""

    label_chirho: str
    # The directory GHC and the example are started in, and the source's path from it.
    root_chirho: pathlib_chirho.Path
    source_chirho: str
    context_chirho: str
    # Preprocessor options of this source alone, after the library's.
    cpp_options_chirho: tuple[str, ...] = ()


@dataclasses_chirho.dataclass
class OutcomeChirho:
    input_chirho: InputChirho
    # One of: plain (GHC ran no preprocessor), equal, refused, different, skipped.
    kind_chirho: str
    detail_chirho: str = ""
    # For an equal source: GHC's output with installation paths cut down.
    portable_chirho: bytes = b""
    # GHC defined `__GLASGOW_HASKELL_ASSERTS_IGNORED__` for the source.
    ignore_asserts_chirho: bool = False

    def manifest_line_chirho(self) -> str:
        words_chirho = [self.kind_chirho, self.input_chirho.label_chirho]
        if self.kind_chirho == "equal":
            words_chirho.append(hashlib_chirho.sha256(self.portable_chirho).hexdigest())
        elif self.kind_chirho in ("refused", "skipped"):
            words_chirho.append(self.detail_chirho)
        return " ".join(words_chirho + ["ignore-asserts"] * self.ignore_asserts_chirho) + "\n"


def run_chirho(*command_chirho: str) -> str:
    return subprocess_chirho.run(command_chirho, capture_output=True, check=True, text=True).stdout


def portable_chirho(output_chirho: bytes) -> bytes:
    """The output with the line markers' absolute paths cut down to file names, and the name
    of GHC's temporary file of package macros replaced by a fixed one."""

    def cut_chirho(line_chirho: bytes) -> bytes:
        match_chirho = MARKER_CHIRHO.match(line_chirho)
        if not match_chirho:
            return line_chirho
        name_chirho = match_chirho.group(2)
        if name_chirho.startswith(b"/"):
            name_chirho = name_chirho.rsplit(b"/", 1)[-1]
            if PACKAGE_MACROS_CHIRHO.fullmatch(name_chirho.decode("utf-8", "replace")):
                name_chirho = PACKAGE_MACROS_NAME_CHIRHO.encode("utf-8")
        return b"# " + match_chirho.group(1) + b' "' + name_chirho + b'"' + match_chirho.group(3)

    return b"\n".join(cut_chirho(line_chirho) for line_chirho in output_chirho.split(b"\n"))


def first_difference_chirho(ghc_chirho: bytes, ours_chirho: bytes) -> str:
    ghc_lines_chirho = ghc_chirho.split(b"\n")
    our_lines_chirho = ours_chirho.split(b"\n")
    for index_chirho in range(max(len(ghc_lines_chirho), len(our_lines_chirho))):
        ghc_line_chirho = ghc_lines_chirho[index_chirho] if index_chirho < len(ghc_lines_chirho) else None
        our_line_chirho = our_lines_chirho[index_chirho] if index_chirho < len(our_lines_chirho) else None
        if ghc_line_chirho != our_line_chirho:
            return f"output line {index_chirho + 1}\n    ghc:  {ghc_line_chirho!r}\n    ours: {our_line_chirho!r}"
    return "no differing line"


@dataclasses_chirho.dataclass
class ClangCommandChirho:
    """The words of the clang command GHC ran, by kind."""

    include_dirs_chirho: list[str]
    macro_words_chirho: list[str]
    forced_includes_chirho: list[str]
    input_chirho: str


def read_command_chirho(clang_command_chirho: str) -> ClangCommandChirho:
    words_chirho = shlex_chirho.split(clang_command_chirho)
    if not words_chirho or pathlib_chirho.Path(words_chirho[0]).name != "clang":
        raise StopChirho(f"GHC did not run clang: {clang_command_chirho}")
    command_chirho = ClangCommandChirho([], [], [], "")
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
            if word_chirho == "-include":
                command_chirho.forced_includes_chirho.append(value_chirho)
        elif word_chirho.startswith("-include"):
            command_chirho.forced_includes_chirho.append(word_chirho[len("-include") :])
        elif word_chirho.startswith("-I"):
            command_chirho.include_dirs_chirho.append(word_chirho[2:])
        elif word_chirho[:2] in ("-D", "-U"):
            command_chirho.macro_words_chirho.append(word_chirho)
        elif word_chirho in REPRODUCED_OPTIONS_CHIRHO:
            pass
        elif word_chirho.startswith("-"):
            raise StopChirho(f"GHC passed clang an option the example does not reproduce: {word_chirho}")
        else:
            inputs_chirho.append(word_chirho)
    if len(inputs_chirho) != 1:
        raise StopChirho(f"expected one input file in: {clang_command_chirho}")
    command_chirho.input_chirho = inputs_chirho[0]
    return command_chirho


def macro_blocks_chirho(text_chirho: bytes) -> list[bytes]:
    """The package blocks of a file of package macros, sorted: GHC lists the packages in the
    order of an internal table, which no build can ask for."""
    return sorted(block_chirho for block_chirho in text_chirho.split(b"\n\n") if block_chirho.strip())


@dataclasses_chirho.dataclass
class SetupChirho:
    """What the whole run found out once."""

    arguments_chirho: argparse_chirho.Namespace
    ours_chirho: pathlib_chirho.Path
    scratch_chirho: pathlib_chirho.Path
    # Installed package name to its version.
    versions_chirho: dict[str, str]
    # Installed package name to the include directory that holds its generated headers.
    generated_dirs_chirho: dict[str, str]


def compare_chirho(setup_chirho: SetupChirho, index_chirho: int, input_chirho: InputChirho) -> OutcomeChirho:
    """Runs GHC and the example on one source and says how they compare."""
    context_chirho = CONTEXTS_CHIRHO[input_chirho.context_chirho]
    user_words_chirho = [*context_chirho.cpp_options_chirho, *input_chirho.cpp_options_chirho]
    include_dirs_chirho = list(context_chirho.include_dirs_chirho)
    if context_chirho.generated_chirho:
        include_dirs_chirho.append(setup_chirho.generated_dirs_chirho[context_chirho.generated_chirho])
    ghc_output_chirho = setup_chirho.scratch_chirho / f"{index_chirho}.hspp"
    temporary_chirho = setup_chirho.scratch_chirho / f"{index_chirho}.tmp"
    temporary_chirho.mkdir()
    ghc_run_chirho = subprocess_chirho.run(
        [
            setup_chirho.arguments_chirho.ghc,
            "-E",
            "-v3",
            "-keep-tmp-files",
            "-hide-all-packages",
            *(word_chirho for package_chirho in context_chirho.packages_chirho for word_chirho in ("-package", package_chirho)),
            *(f"-optP{word_chirho}" for word_chirho in user_words_chirho),
            *(f"-I{directory_chirho}" for directory_chirho in include_dirs_chirho),
            input_chirho.source_chirho,
            "-o",
            str(ghc_output_chirho),
        ],
        cwd=input_chirho.root_chirho,
        capture_output=True,
        check=False,
        text=True,
        env={**os_chirho.environ, "TMPDIR": str(temporary_chirho)},
    )
    label_chirho = input_chirho.label_chirho
    log_chirho = ghc_run_chirho.stderr.splitlines()
    clang_refused_chirho = PREPROCESSOR_FAILED_CHIRHO in ghc_run_chirho.stderr
    if ghc_run_chirho.returncode != 0 and not clang_refused_chirho:
        reason_chirho = GHC_ERROR_CHIRHO.search(ghc_run_chirho.stderr)
        if PREPROCESSOR_LINE_CHIRHO in log_chirho or not reason_chirho:
            raise StopChirho(f"ghc -E failed on {label_chirho}:\n{ghc_run_chirho.stderr}")
        return OutcomeChirho(input_chirho, "skipped", reason_chirho.group(1).strip())
    if PREPROCESSOR_LINE_CHIRHO not in log_chirho:
        return OutcomeChirho(input_chirho, "plain")

    command_chirho = read_command_chirho(log_chirho[log_chirho.index(PREPROCESSOR_LINE_CHIRHO) + 1])
    if command_chirho.input_chirho != input_chirho.source_chirho:
        raise StopChirho(f"GHC preprocessed {command_chirho.input_chirho} for {label_chirho}")
    # The user's words come first, with an `-include FILE` pair among them taken out by
    # clang's own reading of the command.
    user_macro_words_chirho = [word_chirho for word_chirho in user_words_chirho if word_chirho[:2] in ("-D", "-U")]
    user_includes_chirho = [
        after_chirho for word_chirho, after_chirho in zip(user_words_chirho, user_words_chirho[1:]) if word_chirho == "-include"
    ]
    ignore_asserts_chirho = ASSERTS_WORD_CHIRHO in command_chirho.macro_words_chirho
    ghc_words_chirho = [word_chirho for word_chirho in GHC_MACRO_WORDS_CHIRHO if ignore_asserts_chirho or word_chirho != ASSERTS_WORD_CHIRHO]
    if command_chirho.macro_words_chirho != user_macro_words_chirho + ghc_words_chirho:
        raise StopChirho(f"GHC's macro words for {label_chirho} are not the ones the example follows: {command_chirho.macro_words_chirho}")
    *leading_chirho, version_header_chirho, macros_file_chirho = command_chirho.forced_includes_chirho
    if (
        leading_chirho != user_includes_chirho
        or pathlib_chirho.Path(version_header_chirho).name != "ghcversion.h"
        or not PACKAGE_MACROS_CHIRHO.search(macros_file_chirho)
    ):
        raise StopChirho(f"GHC's forced includes for {label_chirho} are not the ones the example follows: {command_chirho.forced_includes_chirho}")

    our_macros_chirho = setup_chirho.scratch_chirho / f"{index_chirho}.macros"
    our_run_chirho = subprocess_chirho.run(
        [
            str(setup_chirho.ours_chirho),
            "--ghc-version-header",
            version_header_chirho,
            "--package-macros-name",
            macros_file_chirho,
            "--write-package-macros",
            str(our_macros_chirho),
            *(
                word_chirho
                for package_chirho in context_chirho.packages_chirho
                for word_chirho in ("--package", f"{package_chirho}-{setup_chirho.versions_chirho[package_chirho]}")
            ),
            *(["--ignore-asserts"] if ignore_asserts_chirho else []),
            *(f"-I{directory_chirho}" for directory_chirho in command_chirho.include_dirs_chirho),
            *(f"-optP{word_chirho}" for word_chirho in user_words_chirho),
            input_chirho.source_chirho,
        ],
        cwd=input_chirho.root_chirho,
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
            return OutcomeChirho(input_chirho, "refused", where_chirho, ignore_asserts_chirho=ignore_asserts_chirho)
        return OutcomeChirho(input_chirho, "different", f"clang refuses it at {where_chirho}, ours: {our_message_chirho or 'accepted it'}")
    if our_run_chirho.returncode != 0:
        return OutcomeChirho(input_chirho, "different", f"refused: {our_message_chirho}")

    # `ghc -E` puts one line of its own in front of what clang wrote.
    own_line_chirho = b'{-# LINE 1 "' + input_chirho.source_chirho.encode("utf-8") + b'" #-}\n'
    ghc_bytes_chirho = ghc_output_chirho.read_bytes()
    if not ghc_bytes_chirho.startswith(own_line_chirho):
        raise StopChirho(f"ghc -E on {label_chirho} does not start with its LINE pragma")
    ghc_bytes_chirho = ghc_bytes_chirho[len(own_line_chirho) :]
    if our_run_chirho.stdout != ghc_bytes_chirho:
        if setup_chirho.arguments_chirho.keep:
            stem_chirho = label_chirho.replace("/", "__")
            (setup_chirho.arguments_chirho.keep / f"{stem_chirho}.ghc").write_bytes(ghc_bytes_chirho)
            (setup_chirho.arguments_chirho.keep / f"{stem_chirho}.ours").write_bytes(our_run_chirho.stdout)
        return OutcomeChirho(input_chirho, "different", first_difference_chirho(ghc_bytes_chirho, our_run_chirho.stdout))
    ghc_macros_chirho = pathlib_chirho.Path(macros_file_chirho).read_bytes()
    if macro_blocks_chirho(ghc_macros_chirho) != macro_blocks_chirho(our_macros_chirho.read_bytes()):
        return OutcomeChirho(input_chirho, "different", f"the package macros differ from GHC's {macros_file_chirho}")
    return OutcomeChirho(input_chirho, "equal", portable_chirho=portable_chirho(ghc_bytes_chirho), ignore_asserts_chirho=ignore_asserts_chirho)


def control_arguments_chirho(source_chirho: pathlib_chirho.Path) -> tuple[str, ...]:
    """The preprocessor options of a control: one word a line in `NAME.args`."""
    arguments_chirho = source_chirho.with_suffix(".args")
    if not arguments_chirho.is_file():
        return ()
    return tuple(line_chirho for line_chirho in arguments_chirho.read_text(encoding="utf-8").splitlines() if line_chirho)


def inputs_chirho(only_chirho: str) -> tuple[int, list[InputChirho]]:
    """The number of library sources, and every input: those sources and the control runs."""
    looked_at_chirho = 0
    found_chirho: list[InputChirho] = []
    for library_chirho in CONTEXTS_CHIRHO:
        root_chirho = LIBRARIES_CHIRHO / library_chirho
        source_dir_chirho = root_chirho / CONTEXTS_CHIRHO[library_chirho].source_dir_chirho
        sources_chirho = sorted([*source_dir_chirho.rglob("*.hs"), *source_dir_chirho.rglob("*.hs-boot")])
        if not sources_chirho:
            raise SystemExit(f"no Haskell sources under {root_chirho}")
        for path_chirho in sources_chirho:
            source_chirho = path_chirho.relative_to(root_chirho).as_posix()
            label_chirho = f"libraries/{library_chirho}/{source_chirho}"
            if only_chirho not in label_chirho:
                continue
            looked_at_chirho += 1
            found_chirho.append(InputChirho(label_chirho, root_chirho, source_chirho, library_chirho))
    for path_chirho in sorted(CONTROLS_CHIRHO.glob("*.hs")):
        for context_chirho in CONTROL_CONTEXTS_CHIRHO:
            label_chirho = f"controls-chirho/{path_chirho.stem}.{context_chirho}"
            if only_chirho in label_chirho:
                found_chirho.append(InputChirho(label_chirho, CONTROLS_CHIRHO, path_chirho.name, context_chirho, control_arguments_chirho(path_chirho)))
    return looked_at_chirho, found_chirho


def packages_text_chirho(ghc_pkg_chirho: str) -> str:
    """The installed packages' versions and modules, one fact a line."""
    lines_chirho: list[str] = []
    for package_chirho in RECORDED_PACKAGES_CHIRHO:
        version_chirho = run_chirho(ghc_pkg_chirho, "field", package_chirho, "version", "--simple-output").strip()
        lines_chirho.append(f"package {package_chirho} {version_chirho}")
        for field_chirho, word_chirho in (("exposed-modules", "exposed"), ("hidden-modules", "hidden")):
            value_chirho = run_chirho(ghc_pkg_chirho, "field", package_chirho, field_chirho).partition(":")[2]
            # A list that has a reexport in it is set apart by commas, any other by spaces.
            entries_chirho = value_chirho.split(",") if "," in value_chirho else value_chirho.split()
            for entry_chirho in entries_chirho:
                words_chirho = entry_chirho.split()
                if len(words_chirho) == 1:
                    lines_chirho.append(f"{word_chirho} {words_chirho[0]}")
                elif len(words_chirho) == 3 and words_chirho[1] == "from" and field_chirho == "exposed-modules":
                    lines_chirho.append(f"reexported {words_chirho[0]} {words_chirho[2].split(':', 1)[1]}")
                elif words_chirho:
                    raise SystemExit(f"ghc-pkg lists {entry_chirho.strip()!r} in {field_chirho} of {package_chirho}")
    return "\n".join(lines_chirho) + "\n"


def main_chirho() -> int:
    parser_chirho = argparse_chirho.ArgumentParser(description=__doc__, formatter_class=argparse_chirho.RawDescriptionHelpFormatter)
    parser_chirho.add_argument("--ours", required=True, type=pathlib_chirho.Path)
    parser_chirho.add_argument("--ghc", default="ghc")
    parser_chirho.add_argument("--ghc-pkg", default="ghc-pkg")
    parser_chirho.add_argument("--only", default="")
    parser_chirho.add_argument("--keep", type=pathlib_chirho.Path)
    parser_chirho.add_argument("--jobs", type=int, default=4)
    parser_chirho.add_argument("--write", action="store_true")
    arguments_chirho = parser_chirho.parse_args()

    version_chirho = run_chirho(arguments_chirho.ghc, "--numeric-version").strip()
    if version_chirho != GHC_VERSION_CHIRHO:
        raise SystemExit(f"this comparison is for GHC {GHC_VERSION_CHIRHO}, and {arguments_chirho.ghc} is {version_chirho}")
    if f'("target platform string","{TARGET_CHIRHO}")' not in run_chirho(arguments_chirho.ghc, "--info"):
        raise SystemExit(f"this comparison is for {TARGET_CHIRHO}, and {arguments_chirho.ghc} compiles for another target")
    if arguments_chirho.only and arguments_chirho.write:
        raise SystemExit("--write needs the whole comparison, so it cannot go with --only")
    if arguments_chirho.keep:
        arguments_chirho.keep.mkdir(parents=True, exist_ok=True)
    versions_chirho = {
        package_chirho: run_chirho(arguments_chirho.ghc_pkg, "field", package_chirho, "version", "--simple-output").strip()
        for package_chirho in RECORDED_PACKAGES_CHIRHO
    }
    generated_dirs_chirho = {}
    for package_chirho in {context_chirho.generated_chirho for context_chirho in CONTEXTS_CHIRHO.values()} - {None}:
        directories_chirho = run_chirho(arguments_chirho.ghc_pkg, "field", package_chirho, "include-dirs", "--simple-output").split()
        with_headers_chirho = [directory_chirho for directory_chirho in directories_chirho if (pathlib_chirho.Path(directory_chirho) / "HsBaseConfig.h").is_file()]
        if not with_headers_chirho:
            raise SystemExit(f"no include directory of the installed {package_chirho} holds its generated headers")
        generated_dirs_chirho[package_chirho] = with_headers_chirho[0]

    looked_at_chirho, candidates_chirho = inputs_chirho(arguments_chirho.only)
    with tempfile_chirho.TemporaryDirectory() as scratch_chirho:
        setup_chirho = SetupChirho(arguments_chirho, arguments_chirho.ours.resolve(), pathlib_chirho.Path(scratch_chirho), versions_chirho, generated_dirs_chirho)
        with futures_chirho.ThreadPoolExecutor(max_workers=arguments_chirho.jobs) as pool_chirho:
            pending_chirho = [
                pool_chirho.submit(compare_chirho, setup_chirho, index_chirho, candidate_chirho)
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
    plain_chirho = of_kind_chirho("plain")
    for outcome_chirho in different_chirho:
        print(f"different: {outcome_chirho.input_chirho.label_chirho}: {outcome_chirho.detail_chirho}")
    for outcome_chirho in refused_chirho:
        print(f"refused by both: {outcome_chirho.input_chirho.label_chirho} at {outcome_chirho.detail_chirho}")
    for outcome_chirho in skipped_chirho:
        print(f"skipped, GHC rejects it: {outcome_chirho.input_chirho.label_chirho}: {outcome_chirho.detail_chirho}")
    controls_chirho = [outcome_chirho for outcome_chirho in outcomes_chirho if outcome_chirho.input_chirho.root_chirho == CONTROLS_CHIRHO]
    compared_chirho = len(equal_chirho) + len(refused_chirho) + len(different_chirho)
    print(
        f"GHC {version_chirho}: {looked_at_chirho} library sources and {len(controls_chirho)} control runs; "
        f"{compared_chirho} of the {len(outcomes_chirho)} use CPP: "
        f"{len(equal_chirho)} equal output, {len(refused_chirho)} refused by both at the same line, "
        f"{len(different_chirho)} different; {len(plain_chirho)} do not use it, {len(skipped_chirho)} skipped"
    )
    if compared_chirho == 0:
        raise SystemExit("no source used CPP, so nothing was compared")
    if different_chirho:
        return 1
    if arguments_chirho.only:
        return 0

    not_equal_chirho = [outcome_chirho.input_chirho.label_chirho for outcome_chirho in controls_chirho if outcome_chirho.kind_chirho != "equal"]
    if not_equal_chirho:
        raise SystemExit(f"a control must be preprocessed by both: {not_equal_chirho}")
    kept_chirho: dict[pathlib_chirho.Path, bytes] = {
        MANIFEST_CHIRHO: "".join(outcome_chirho.manifest_line_chirho() for outcome_chirho in outcomes_chirho).encode("utf-8"),
        PACKAGES_CHIRHO: packages_text_chirho(arguments_chirho.ghc_pkg).encode("utf-8"),
    }
    for outcome_chirho in controls_chirho:
        stem_chirho = pathlib_chirho.Path(outcome_chirho.input_chirho.source_chirho).stem
        kept_chirho[EXPECTED_CHIRHO / f"{stem_chirho}.{outcome_chirho.input_chirho.context_chirho}.expected"] = outcome_chirho.portable_chirho
    stale_chirho = [path_chirho for path_chirho, data_chirho in kept_chirho.items() if not path_chirho.is_file() or path_chirho.read_bytes() != data_chirho]
    stray_chirho = sorted(set(EXPECTED_CHIRHO.glob("*")) - set(kept_chirho))
    if arguments_chirho.write:
        EXPECTED_CHIRHO.mkdir(exist_ok=True)
        for path_chirho in stale_chirho:
            path_chirho.write_bytes(kept_chirho[path_chirho])
        print(f"{len(kept_chirho)} reference files, {len(stale_chirho)} written")
        if stray_chirho:
            raise SystemExit("expected outputs no control has; remove them:\n" + "\n".join(f"  {path_chirho}" for path_chirho in stray_chirho))
        return 0
    for path_chirho in [*stale_chirho, *stray_chirho]:
        print(f"not what GHC gives now: {path_chirho.relative_to(CRATE_CHIRHO)}")
    print(f"{len(kept_chirho)} reference files, {len(stale_chirho) + len(stray_chirho)} not current")
    return 1 if stale_chirho or stray_chirho else 0


if __name__ == "__main__":
    raise SystemExit(main_chirho())
