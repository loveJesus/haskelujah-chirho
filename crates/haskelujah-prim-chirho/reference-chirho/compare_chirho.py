#!/usr/bin/env python3
# For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

"""Regenerate the primitive interfaces reference from GHC 9.14.1.

See the primitive interfaces workflow. No checkout, Cabal build, network or
writes into the release tree. The Rust build does not run this program.
"""

import argparse
import hashlib
import os
from pathlib import Path
import signal
import subprocess
import tarfile
import tempfile

HERE_CHIRHO = Path(__file__).resolve().parent
VENDOR_CHIRHO = HERE_CHIRHO.parent / "vendor-chirho" / "ghc-9.14.1"
RELEASE_CHIRHO = "2a83779c9af86554a3289f2787a38d6aa83d00d136aa9f920361dd693c101e77"
INPUTS_CHIRHO = ("Main", "AccessOps", "Parser", "ParserM", "Lexer", "Syntax")


def release_chirho(tarball_chirho, scratch_chirho):
    """Only the six required generator sources are materialized."""
    paths_chirho = {f"ghc-9.14.1/utils/genprimopcode/{module_chirho}.hs":
                    scratch_chirho / f"{module_chirho}.hs" for module_chirho in INPUTS_CHIRHO}
    paths_chirho["ghc-9.14.1/LICENSE"] = VENDOR_CHIRHO / "LICENSE"
    paths_chirho["ghc-9.14.1/compiler/GHC/Builtin/primops.txt.pp"] = VENDOR_CHIRHO / "primops.txt.pp"
    with tarball_chirho.open("rb") as source_chirho:
        if hashlib.file_digest(source_chirho, "sha256").hexdigest() != RELEASE_CHIRHO:
            raise ValueError("expected the GHC 9.14.1 source tarball")
        source_chirho.seek(0)
        with tarfile.open(fileobj=source_chirho, mode="r|xz") as archive_chirho:
            for entry_chirho in archive_chirho:
                destination_chirho = paths_chirho.pop(entry_chirho.name, None)
                if destination_chirho is None:
                    continue
                if not entry_chirho.isfile():
                    raise ValueError(entry_chirho.name)
                with archive_chirho.extractfile(entry_chirho) as content_chirho:
                    data_chirho = content_chirho.read()
                if destination_chirho.parent == VENDOR_CHIRHO:
                    if data_chirho != destination_chirho.read_bytes():
                        raise ValueError(f"changed vendor file {destination_chirho.name}")
                else:
                    destination_chirho.write_bytes(data_chirho)
                if not paths_chirho:
                    break
    if paths_chirho:
        raise ValueError(f"missing source entries {sorted(paths_chirho)}")


def run_chirho(work_chirho, argv_chirho, stdin_chirho=b""):
    with subprocess.Popen(argv_chirho, cwd=work_chirho, stdin=subprocess.PIPE,
                          stdout=subprocess.PIPE, start_new_session=True,
                          env={"PATH": os.environ["PATH"], "TMPDIR": str(work_chirho),
                               "HOME": str(work_chirho), "LC_ALL": "en_US.UTF-8"}) as child_chirho:
        try:
            stdout_chirho, _ = child_chirho.communicate(stdin_chirho, timeout=60)
        except subprocess.TimeoutExpired:
            if child_chirho.returncode is None:
                try:
                    os.killpg(child_chirho.pid, signal.SIGKILL)
                except ProcessLookupError:
                    pass
            child_chirho.communicate()
            raise
        if child_chirho.returncode != 0:
            raise subprocess.CalledProcessError(child_chirho.returncode, argv_chirho)
        return stdout_chirho


def answers_chirho(work_chirho):
    if run_chirho(work_chirho, ["ghc", "--numeric-version"]) != b"9.14.1\n":
        raise ValueError("the reference compiler must be GHC 9.14.1")
    libdir_chirho = run_chirho(work_chirho, ["ghc", "--print-libdir"]).decode().strip()
    input_chirho = run_chirho(work_chirho, [
        "clang", "-E", "-undef", "-traditional", "-P", "-x", "assembler-with-cpp",
        VENDOR_CHIRHO / "primops.txt.pp",
    ])
    base_chirho = ["ghc", "-v0", "-O0", "-outputdir", work_chirho]
    run_chirho(work_chirho, [
        *base_chirho, "-package", "ghc", "-Wall", "-Werror",
        HERE_CHIRHO / "PrimReferenceChirho.hs", "-o", "api-chirho",
    ])
    # Generator Main and API Main must use different object directories.
    run_chirho(work_chirho, [
        "ghc", "-v0", "-O0", "-outputdir", work_chirho / "generator-chirho",
        "-main-is", "AttributesChirho", "Main.hs", HERE_CHIRHO / "AttributesChirho.hs",
        "-o", "attributes-chirho",
    ])
    return {
        "api-chirho.tsv": run_chirho(work_chirho, ["./api-chirho"]),
        "arena-chirho.tsv": run_chirho(work_chirho, ["./api-chirho", "--arena-chirho"]),
        "wrappers-chirho.tsv": run_chirho(work_chirho, [
            "./api-chirho", "--wrappers-chirho", libdir_chirho,
        ]),
        "exports-chirho.tsv": run_chirho(work_chirho, ["./api-chirho", "--exports-chirho"]),
        "attributes-chirho.tsv": run_chirho(work_chirho, ["./attributes-chirho"], input_chirho),
        "make-haskell-wrappers.txt": run_chirho(work_chirho, [
            "./attributes-chirho", "--make-haskell-wrappers",
        ], input_chirho),
    }


def main_chirho():
    parser_chirho = argparse.ArgumentParser(description=__doc__)
    parser_chirho.add_argument("tarball_chirho", type=Path)
    parser_chirho.add_argument("--output-chirho", type=Path, help="new directory for line comparisons")
    args_chirho = parser_chirho.parse_args()
    os.umask(0o077)
    with tempfile.TemporaryDirectory(prefix="prim-reference-chirho-") as path_chirho:
        work_chirho = Path(path_chirho)
        release_chirho(args_chirho.tarball_chirho, work_chirho)
        rows_chirho = answers_chirho(work_chirho)
    expected_chirho = {}
    for line_chirho in (HERE_CHIRHO / "sha256-chirho.txt").read_text().splitlines():
        if line_chirho and not line_chirho.startswith("#"):
            digest_chirho, name_chirho = line_chirho.split("  ")
            expected_chirho[name_chirho] = digest_chirho
    if args_chirho.output_chirho:
        args_chirho.output_chirho.mkdir()
        for name_chirho, contents_chirho in rows_chirho.items():
            (args_chirho.output_chirho / name_chirho).write_bytes(contents_chirho)
    changed_chirho = []
    for name_chirho in ("LICENSE", "primops.txt.pp"):
        rows_chirho[name_chirho] = (VENDOR_CHIRHO / name_chirho).read_bytes()
    for name_chirho, contents_chirho in rows_chirho.items():
        digest_chirho = hashlib.sha256(contents_chirho).hexdigest()
        print(name_chirho, len(contents_chirho), digest_chirho)
        if expected_chirho.pop(name_chirho, None) != digest_chirho:
            changed_chirho.append(name_chirho)
    if changed_chirho or expected_chirho:
        raise SystemExit(f"reference drift: {changed_chirho}, unused: {sorted(expected_chirho)}")


if __name__ == "__main__":
    main_chirho()
