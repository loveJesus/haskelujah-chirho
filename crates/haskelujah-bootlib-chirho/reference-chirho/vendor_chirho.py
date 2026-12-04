#!/usr/bin/env python3
# For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)
"""Copies GHC 9.14.1's ghc-internal, ghc-prim and base libraries into this crate, unmodified.

The sources come out of the published source tarball, whose SHA-256 is checked first, so
every vendored byte is tied to the release. The five headers GHC's build generates for a
target (`ghcversion.h`, `ghcautoconf.h`, `ghcplatform.h`, `HsBaseConfig.h`,
`EventConfig.h`) are not in the tarball: they are copied from an installed GHC 9.14.1 for
that target, found through `ghc-pkg`.

    vendor_chirho.py --tarball <ghc-9.14.1-src.tar.xz> [--ghc ghc] [--ghc-pkg ghc-pkg] [--check]

Without `--check` the script writes `vendor-chirho/ghc-*`, the list of hashes
`vendor-chirho/SHA256SUMS-chirho` and the table `src/embedded_chirho.rs`. With `--check` it
writes nothing and fails when any of them differs from what it would write, or when the
vendored tree holds a file it would not write.

Left out of each library: `tests/`, and in ghc-internal `gmp/` (the bundled sources of the
GMP backend; this compiler uses the native one) and `configure` (autoconf's output for
`configure.ac`, which is vendored).

workflow: next-pipeline-chirho/sources-chirho/boot-libraries-chirho
"""

import argparse as argparse_chirho
import hashlib as hashlib_chirho
import pathlib as pathlib_chirho
import subprocess as subprocess_chirho
import tarfile as tarfile_chirho

GHC_VERSION_CHIRHO = "9.14.1"
TARGET_CHIRHO = "aarch64-apple-darwin"
# https://downloads.haskell.org/ghc/9.14.1/ghc-9.14.1-src.tar.xz, as its SHA256SUMS lists it.
TARBALL_SHA256_CHIRHO = "2a83779c9af86554a3289f2787a38d6aa83d00d136aa9f920361dd693c101e77"
SOURCE_ROOT_CHIRHO = f"ghc-{GHC_VERSION_CHIRHO}"
TARGET_ROOT_CHIRHO = f"ghc-{GHC_VERSION_CHIRHO}-{TARGET_CHIRHO}"

# Library, and what is left out of it: a name ending in a slash is a directory.
LIBRARIES_CHIRHO = {
    "ghc-internal": ("gmp/", "tests/", "configure"),
    "ghc-prim": (),
    "base": ("tests/",),
}
# Single files of the source tree, by their path in it.
SOURCE_FILES_CHIRHO = ("LICENSE", "rts/include/MachDeps.h", "rts/include/rts/Signals.h")
# Generated headers: the package whose include directory holds them, and where they go.
GENERATED_CHIRHO = {
    "rts": ("rts/include", ("ghcversion.h", "ghcautoconf.h", "ghcplatform.h")),
    "ghc-internal": ("ghc-internal/include", ("HsBaseConfig.h", "EventConfig.h")),
}
# Files of a library's root that the compiler reads; `src/` and `include/` it reads whole.
EMBEDDED_ROOT_FILES_CHIRHO = ("LICENSE", "Dummy.hs")
EMBEDDED_ROOT_SUFFIXES_CHIRHO = (".cabal", ".cabal.in", ".buildinfo.in")

CRATE_CHIRHO = pathlib_chirho.Path(__file__).resolve().parent.parent
VENDOR_CHIRHO = CRATE_CHIRHO / "vendor-chirho"
HASHES_CHIRHO = VENDOR_CHIRHO / "SHA256SUMS-chirho"
TABLE_CHIRHO = CRATE_CHIRHO / "src" / "embedded_chirho.rs"

TABLE_HEAD_CHIRHO = """\
// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! The files the compiler reads out of `vendor-chirho/`, by their path under it, sorted by
//! the bytes of the path. Written by `reference-chirho/vendor_chirho.py`; a change belongs
//! in that script, not here.
//! workflow: next-pipeline-chirho/sources-chirho/boot-libraries-chirho

macro_rules! embedded_chirho {
    ($($path_chirho:literal)*) => {
        &[$(($path_chirho, include_str!(concat!("../vendor-chirho/", $path_chirho)))),*]
    };
}

#[rustfmt::skip]
pub(crate) static EMBEDDED_CHIRHO: &[(&str, &str)] = embedded_chirho![
"""


def run_chirho(*command_chirho: str) -> str:
    return subprocess_chirho.run(command_chirho, capture_output=True, check=True, text=True).stdout


def sha256_chirho(data_chirho: bytes) -> str:
    return hashlib_chirho.sha256(data_chirho).hexdigest()


def from_tarball_chirho(tarball_chirho: pathlib_chirho.Path) -> dict[str, bytes]:
    """The vendored source files, by their path under `vendor-chirho/`."""
    digest_chirho = hashlib_chirho.sha256()
    with tarball_chirho.open("rb") as stream_chirho:
        while block_chirho := stream_chirho.read(1 << 20):
            digest_chirho.update(block_chirho)
    if digest_chirho.hexdigest() != TARBALL_SHA256_CHIRHO:
        raise SystemExit(
            f"{tarball_chirho} is not the published GHC {GHC_VERSION_CHIRHO} source tarball:\n"
            f"  expected {TARBALL_SHA256_CHIRHO}\n  found    {digest_chirho.hexdigest()}"
        )
    files_chirho: dict[str, bytes] = {}
    wanted_files_chirho = {f"{SOURCE_ROOT_CHIRHO}/{path_chirho}" for path_chirho in SOURCE_FILES_CHIRHO}
    with tarfile_chirho.open(tarball_chirho, "r:xz") as archive_chirho:
        for member_chirho in archive_chirho:
            name_chirho = member_chirho.name
            wanted_chirho = name_chirho in wanted_files_chirho
            for library_chirho, left_out_chirho in LIBRARIES_CHIRHO.items():
                root_chirho = f"{SOURCE_ROOT_CHIRHO}/libraries/{library_chirho}/"
                if not name_chirho.startswith(root_chirho):
                    continue
                inside_chirho = name_chirho[len(root_chirho) :]
                wanted_chirho = not any(
                    inside_chirho.startswith(part_chirho) if part_chirho.endswith("/") else inside_chirho == part_chirho
                    for part_chirho in left_out_chirho
                )
            if not wanted_chirho or member_chirho.isdir():
                continue
            if not member_chirho.isreg():
                raise SystemExit(f"{name_chirho} is not a regular file in the tarball")
            reader_chirho = archive_chirho.extractfile(member_chirho)
            assert reader_chirho is not None
            files_chirho[name_chirho] = reader_chirho.read()
    for path_chirho in wanted_files_chirho:
        if path_chirho not in files_chirho:
            raise SystemExit(f"the tarball has no {path_chirho}")
    for library_chirho in LIBRARIES_CHIRHO:
        if not any(name_chirho.startswith(f"{SOURCE_ROOT_CHIRHO}/libraries/{library_chirho}/src/") or library_chirho == "ghc-prim" for name_chirho in files_chirho):
            raise SystemExit(f"the tarball has no sources of {library_chirho}")
    return files_chirho


def from_installation_chirho(ghc_chirho: str, ghc_pkg_chirho: str) -> dict[str, bytes]:
    """The generated headers of the installed GHC, by their path under `vendor-chirho/`."""
    version_chirho = run_chirho(ghc_chirho, "--numeric-version").strip()
    if version_chirho != GHC_VERSION_CHIRHO:
        raise SystemExit(f"the generated headers must come from GHC {GHC_VERSION_CHIRHO}, and {ghc_chirho} is {version_chirho}")
    if f'("target platform string","{TARGET_CHIRHO}")' not in run_chirho(ghc_chirho, "--info"):
        raise SystemExit(f"{ghc_chirho} does not compile for {TARGET_CHIRHO}")
    if GHC_VERSION_CHIRHO not in run_chirho(ghc_pkg_chirho, "--version"):
        raise SystemExit(f"{ghc_pkg_chirho} is not GHC {GHC_VERSION_CHIRHO}'s")
    files_chirho: dict[str, bytes] = {}
    for package_chirho, (destination_chirho, headers_chirho) in GENERATED_CHIRHO.items():
        directories_chirho = run_chirho(ghc_pkg_chirho, "field", package_chirho, "include-dirs", "--simple-output").split()
        for header_chirho in headers_chirho:
            found_chirho = [
                pathlib_chirho.Path(directory_chirho) / header_chirho
                for directory_chirho in directories_chirho
                if (pathlib_chirho.Path(directory_chirho) / header_chirho).is_file()
            ]
            if not found_chirho:
                raise SystemExit(f"{header_chirho} is in no include directory of the installed {package_chirho}")
            files_chirho[f"{TARGET_ROOT_CHIRHO}/{destination_chirho}/{header_chirho}"] = found_chirho[0].read_bytes()
    return files_chirho


def is_embedded_chirho(path_chirho: str) -> bool:
    if path_chirho.startswith(f"{TARGET_ROOT_CHIRHO}/"):
        return True
    inside_chirho = path_chirho[len(SOURCE_ROOT_CHIRHO) + 1 :]
    if inside_chirho in SOURCE_FILES_CHIRHO:
        return True
    _, library_chirho, *rest_chirho = inside_chirho.split("/")
    assert library_chirho in LIBRARIES_CHIRHO, path_chirho
    if len(rest_chirho) == 1:
        return rest_chirho[0] in EMBEDDED_ROOT_FILES_CHIRHO or rest_chirho[0].endswith(EMBEDDED_ROOT_SUFFIXES_CHIRHO)
    return rest_chirho[0] in ("src", "include")


def main_chirho() -> int:
    parser_chirho = argparse_chirho.ArgumentParser(description=__doc__, formatter_class=argparse_chirho.RawDescriptionHelpFormatter)
    parser_chirho.add_argument("--tarball", required=True, type=pathlib_chirho.Path)
    parser_chirho.add_argument("--ghc", default="ghc")
    parser_chirho.add_argument("--ghc-pkg", default="ghc-pkg")
    parser_chirho.add_argument("--check", action="store_true")
    arguments_chirho = parser_chirho.parse_args()

    files_chirho = from_tarball_chirho(arguments_chirho.tarball)
    files_chirho.update(from_installation_chirho(arguments_chirho.ghc, arguments_chirho.ghc_pkg))
    paths_chirho = sorted(files_chirho)
    embedded_chirho = [path_chirho for path_chirho in paths_chirho if is_embedded_chirho(path_chirho)]
    for path_chirho in paths_chirho:
        if not path_chirho.isascii() or any(character_chirho in path_chirho for character_chirho in '"\\ \n'):
            raise SystemExit(f"the path {path_chirho!r} cannot be listed")
    for path_chirho in embedded_chirho:
        try:
            files_chirho[path_chirho].decode("utf-8")
        except UnicodeDecodeError as error_chirho:
            raise SystemExit(f"{path_chirho} is not UTF-8, so it cannot be embedded as text: {error_chirho}") from error_chirho

    hashes_chirho = "".join(f"{sha256_chirho(files_chirho[path_chirho])}  {path_chirho}\n" for path_chirho in paths_chirho)
    table_chirho = TABLE_HEAD_CHIRHO + "".join(f'    "{path_chirho}"\n' for path_chirho in embedded_chirho) + "];\n"
    generated_chirho = {HASHES_CHIRHO: hashes_chirho.encode("utf-8"), TABLE_CHIRHO: table_chirho.encode("utf-8")}
    wanted_chirho = {VENDOR_CHIRHO / path_chirho: data_chirho for path_chirho, data_chirho in files_chirho.items()} | generated_chirho

    present_chirho = {
        path_chirho
        for root_chirho in (VENDOR_CHIRHO / SOURCE_ROOT_CHIRHO, VENDOR_CHIRHO / TARGET_ROOT_CHIRHO)
        for path_chirho in root_chirho.rglob("*")
        if not path_chirho.is_dir()
    }
    stray_chirho = sorted(present_chirho - set(wanted_chirho))
    changed_chirho = sorted(
        path_chirho for path_chirho, data_chirho in wanted_chirho.items() if not path_chirho.is_file() or path_chirho.is_symlink() or path_chirho.read_bytes() != data_chirho
    )
    total_chirho = sum(len(data_chirho) for data_chirho in files_chirho.values())
    summary_chirho = f"{len(paths_chirho)} files, {total_chirho} bytes; {len(embedded_chirho)} embedded, {sum(len(files_chirho[path_chirho]) for path_chirho in embedded_chirho)} bytes"
    if arguments_chirho.check:
        for path_chirho in stray_chirho:
            print(f"not from GHC: {path_chirho.relative_to(CRATE_CHIRHO)}")
        for path_chirho in changed_chirho:
            print(f"differs or is missing: {path_chirho.relative_to(CRATE_CHIRHO)}")
        print(f"{summary_chirho}; {len(changed_chirho)} differ, {len(stray_chirho)} stray")
        return 1 if stray_chirho or changed_chirho else 0
    if stray_chirho:
        raise SystemExit("files in the vendored tree that GHC does not have; remove them first:\n" + "\n".join(f"  {path_chirho}" for path_chirho in stray_chirho))
    for path_chirho in changed_chirho:
        path_chirho.parent.mkdir(parents=True, exist_ok=True)
        path_chirho.write_bytes(wanted_chirho[path_chirho])
    print(f"{summary_chirho}; {len(changed_chirho)} written")
    return 0


if __name__ == "__main__":
    raise SystemExit(main_chirho())
