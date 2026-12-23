#!/usr/bin/env python3
# For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)
"""Makes the library interface file from an installed GHC 9.14.1.

    python3 -I pack_interfaces_chirho.py --ghc-source <GHC's source tree> --build <scratch directory>

It compiles the exporter with that GHC, runs it, and writes to the crate's
`interfaces-chirho/` the compressed file, GHC's own counts, the libraries' licences and
the hashes. The same GHC installation gives the same bytes. Another target needs one run
on a machine of that target.

workflow: next-pipeline-chirho/sources-chirho/library-interfaces-chirho
"""

import argparse
import hashlib
import pathlib
import subprocess
import zlib

HERE_CHIRHO = pathlib.Path(__file__).resolve().parent
OUTPUT_CHIRHO = HERE_CHIRHO.parent.parent / "interfaces-chirho"
VERSION_CHIRHO = "9.14.1"
HEADER_CHIRHO = (
    "For God so loved the world, that he gave his only begotten Son, that whosoever "
    "believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)"
)


def run_chirho(command_chirho: list[str]) -> str:
    return subprocess.run(command_chirho, check=True, capture_output=True, text=True).stdout.strip()


def licences_chirho(source_chirho: pathlib.Path, packages_chirho: list[str]) -> str:
    """GHC's licence, then each package's, one that several share written once."""
    owners_chirho: dict[str, list[str]] = {(source_chirho / "LICENSE").read_text(): ["ghc"]}
    for package_chirho in packages_chirho:
        directory_chirho = source_chirho / "libraries" / package_chirho
        found_chirho = sorted(directory_chirho.rglob("LICENSE"), key=lambda path_chirho: len(path_chirho.parts))
        if not found_chirho:
            raise SystemExit(f"no licence for {package_chirho} under {directory_chirho}")
        owners_chirho.setdefault(found_chirho[0].read_text(), []).append(package_chirho)
    parts_chirho = [
        HEADER_CHIRHO,
        "The interface file beside this one is made from GHC and the libraries that come with it. "
        "Their licences:",
    ]
    for text_chirho, names_chirho in owners_chirho.items():
        parts_chirho.append(f"==== {', '.join(names_chirho)} ====\n\n{text_chirho.strip()}")
    return "\n\n".join(parts_chirho) + "\n"


def main_chirho() -> None:
    parser_chirho = argparse.ArgumentParser(description=__doc__)
    parser_chirho.add_argument("--ghc", default="ghc", dest="ghc_chirho")
    parser_chirho.add_argument("--ghc-source", type=pathlib.Path, required=True, dest="source_chirho")
    parser_chirho.add_argument("--build", type=pathlib.Path, required=True, dest="build_chirho")
    options_chirho = parser_chirho.parse_args()

    ghc_chirho = options_chirho.ghc_chirho
    version_chirho = run_chirho([ghc_chirho, "--numeric-version"])
    if version_chirho != VERSION_CHIRHO:
        raise SystemExit(f"this is GHC {version_chirho}; the interfaces are {VERSION_CHIRHO}'s")
    libdir_chirho = run_chirho([ghc_chirho, "--print-libdir"])
    build_chirho = options_chirho.build_chirho
    build_chirho.mkdir(parents=True, exist_ok=True)
    exporter_chirho = build_chirho / "export-interfaces-chirho"
    run_chirho([
        ghc_chirho, "-O1", "-Wall", "-Werror", "-package", "ghc", f"-i{HERE_CHIRHO}",
        "-outputdir", str(build_chirho / "objects-chirho"), "-o", str(exporter_chirho),
        str(HERE_CHIRHO / "ExportInterfacesChirho.hs"),
    ])
    raw_path_chirho = build_chirho / "interfaces-chirho.iface"
    counts_path_chirho = OUTPUT_CHIRHO / "counts-chirho.tsv"
    OUTPUT_CHIRHO.mkdir(exist_ok=True)
    platform_chirho = run_chirho([
        str(exporter_chirho), libdir_chirho, str(raw_path_chirho), str(counts_path_chirho)])

    raw_chirho = raw_path_chirho.read_bytes()
    packed_path_chirho = OUTPUT_CHIRHO / f"ghc-{VERSION_CHIRHO}-{platform_chirho}-chirho.iface.zz"
    packed_path_chirho.write_bytes(zlib.compress(raw_chirho, 9))
    packages_chirho = [
        line_chirho.split("\t")[0]
        for line_chirho in counts_path_chirho.read_text().splitlines()
        if not line_chirho.startswith(("#", "package\t", "total\t"))
    ]
    licence_path_chirho = OUTPUT_CHIRHO / "LICENSES-chirho.txt"
    licence_path_chirho.write_text(licences_chirho(options_chirho.source_chirho, packages_chirho))
    sums_chirho = [(hashlib.sha256(raw_chirho).hexdigest(), f"{packed_path_chirho.name} unpacked")] + [
        (hashlib.sha256(path_chirho.read_bytes()).hexdigest(), path_chirho.name)
        for path_chirho in (packed_path_chirho, counts_path_chirho, licence_path_chirho)
    ]
    (OUTPUT_CHIRHO / "SHA256SUMS-chirho").write_text(
        "".join(f"{digest_chirho}  {name_chirho}\n" for digest_chirho, name_chirho in sums_chirho))
    print(f"{packed_path_chirho}: {len(raw_chirho)} bytes, {packed_path_chirho.stat().st_size} packed")


if __name__ == "__main__":
    main_chirho()
