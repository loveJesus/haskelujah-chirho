# For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

"""Read or verify the installed-interface reference. See the exports workflow."""

import collections
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

ROOT_CHIRHO = Path(__file__).resolve().parent
REFERENCE_CHIRHO = ROOT_CHIRHO / "darwin-9.14.1-chirho.tsv"
PACKAGES_CHIRHO = {"base", "ghc-internal", "ghc-prim"}
ModuleChirho = collections.namedtuple(
    "ModuleChirho", "visibility_chirho provider_chirho exports_chirho"
)


def read_exports_chirho(data_chirho):
    """Exact GHC unit strings in name keys. Never manufacture an empty module."""
    lines_chirho = iter(data_chirho.decode("utf-8").splitlines())
    units_chirho = {}
    modules_chirho = {}

    def record_chirho(tag_chirho, *widths_chirho):
        fields_chirho = next(lines_chirho, "").split("\t")
        if (fields_chirho[0] != tag_chirho or len(fields_chirho) not in widths_chirho
                or not all(fields_chirho)):
            raise ValueError(f"missing or malformed {tag_chirho} record")
        return fields_chirho[1:]

    for _package_chirho in PACKAGES_CHIRHO:
        pkg_chirho, _version_chirho, unit_chirho, size_chirho = record_chirho("P", 5)
        if (pkg_chirho not in PACKAGES_CHIRHO or pkg_chirho in units_chirho.values()
                or unit_chirho in units_chirho or int(size_chirho) <= 0):
            raise ValueError("invalid package identity or size")
        units_chirho[unit_chirho] = pkg_chirho
        for _module_chirho in range(int(size_chirho)):
            owner_chirho, name_chirho, vis_chirho, source_chirho, path_chirho, n_chirho = (
                record_chirho("M", 7)
            )
            key_chirho = (owner_chirho, name_chirho)
            if (owner_chirho != pkg_chirho or key_chirho in modules_chirho
                    or vis_chirho not in {"exposed", "hidden"} or int(n_chirho) < 0):
                raise ValueError(f"bad or repeated module {key_chirho}")
            exports_chirho = {}
            for _entry_chirho in range(int(n_chirho)):
                row_chirho = record_chirho("E", 5, 9)
                origin_chirho = tuple(row_chirho[:4])
                parent_chirho = tuple(row_chirho[4:]) or None
                ns_chirho = origin_chirho[2]
                if (ns_chirho not in {"type", "data", "value"}
                        and not ns_chirho.startswith("field:")):
                    raise ValueError(f"unknown namespace {ns_chirho}")
                if (origin_chirho in exports_chirho or ns_chirho == "field:"
                        or parent_chirho and (parent_chirho[2] != "type"
                                             or origin_chirho == parent_chirho)):
                    raise ValueError(f"invalid membership {origin_chirho} in {key_chirho}")
                exports_chirho[origin_chirho] = parent_chirho
            modules_chirho[key_chirho] = ModuleChirho(
                vis_chirho, (source_chirho, path_chirho), exports_chirho
            )
    if next(lines_chirho, None) is not None:
        raise ValueError("unexpected records after last package")
    for key_chirho, mod_chirho in modules_chirho.items():
        provider_chirho, target_chirho = mod_chirho.provider_chirho
        target_chirho = (units_chirho[provider_chirho], target_chirho)
        if modules_chirho[target_chirho].exports_chirho != mod_chirho.exports_chirho:
            raise ValueError(f"package re-export changed {key_chirho}")
        for origin_chirho, parent_chirho in mod_chirho.exports_chirho.items():
            for entity_chirho in (origin_chirho, parent_chirho):
                if entity_chirho and entity_chirho[0] not in units_chirho:
                    raise ValueError(f"unknown original unit in {entity_chirho}")
    return units_chirho, modules_chirho


def measure_chirho():
    ghc_chirho = shutil.which("ghc")
    if not ghc_chirho:
        raise RuntimeError("install the reference GHC 9.14.1 to compare")
    env_chirho = {k_chirho: v_chirho for k_chirho, v_chirho in os.environ.items()
                  if k_chirho not in {"GHC_PACKAGE_PATH", "GHC_ENVIRONMENT", "GHC_LIBDIR"}}
    env_chirho["GHC_ENVIRONMENT"] = "-"
    with tempfile.TemporaryDirectory(suffix="-exports-chirho") as out_chirho:
        env_chirho["TMPDIR"] = out_chirho

        def run_chirho(*cmd_chirho):
            return subprocess.run(cmd_chirho, check=True, cwd=out_chirho, env=env_chirho,
                                  timeout=45, stdout=subprocess.PIPE).stdout

        if (run_chirho(ghc_chirho, "--numeric-version").strip() != b"9.14.1"
                or run_chirho(ghc_chirho, "--print-target-platform").strip()
                != b"aarch64-apple-darwin"):
            raise RuntimeError("reference requires GHC 9.14.1 for aarch64-apple-darwin")
        lib_chirho = run_chirho(ghc_chirho, "--print-libdir").decode().strip()
        exe_chirho = Path(out_chirho) / "exports-chirho"
        run_chirho(ghc_chirho, "-v0", "-Wall", "-Werror", "-O0", "-no-user-package-db",
                   "-package", "ghc", "-outputdir", out_chirho, "-o", exe_chirho,
                   ROOT_CHIRHO / "InstalledExportsChirho.hs")
        return run_chirho(exe_chirho, lib_chirho)


if __name__ == "__main__":
    saved_chirho = REFERENCE_CHIRHO.read_bytes()
    _units_chirho, installed_chirho = read_exports_chirho(saved_chirho)
    if measure_chirho() != saved_chirho:
        raise SystemExit("the current GHC interfaces differ from the retained export reference")
    print(len(installed_chirho), "module entries with",
          sum(len(m_chirho.exports_chirho) for m_chirho in installed_chirho.values()),
          "exports agree byte for byte")
