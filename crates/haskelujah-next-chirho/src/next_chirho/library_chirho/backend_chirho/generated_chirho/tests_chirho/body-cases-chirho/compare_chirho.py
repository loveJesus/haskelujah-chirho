# For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

"""Compare the signed body fixtures against GHC without generating code.

The Rust tests use the same source fragments and the same first column.
Workflow: next-pipeline-chirho/sources-chirho/primitive-interfaces-chirho
"""

import re
import subprocess
import tempfile
from pathlib import Path


HERE_CHIRHO = Path(__file__).resolve().parent


def verdict_chirho(work_chirho, source_chirho):
    path_chirho = work_chirho / "HeaderChirho.hs"
    path_chirho.write_text(source_chirho, encoding="utf-8")
    proc_chirho = subprocess.run(
        [
            "ghc", "-v0", "-fno-code", "-fforce-recomp", "-outputdir", work_chirho,
            "-package", "ghc-internal", "-fdiagnostics-color=never", path_chirho,
        ],
        cwd=work_chirho, capture_output=True, text=True, timeout=15, check=False,
    )
    if proc_chirho.returncode == 0 and not proc_chirho.stderr and not proc_chirho.stdout:
        return "ok"
    code_chirho = re.search(r"error: \[(GHC-\d+)\]", proc_chirho.stderr)
    if proc_chirho.returncode != 1 or not code_chirho or "warning:" in proc_chirho.stderr:
        raise RuntimeError(f"unexpected GHC result {proc_chirho.returncode} {proc_chirho.stderr}")
    return code_chirho[1]


def main_chirho():
    version_chirho = subprocess.check_output(["ghc", "--numeric-version"], text=True, timeout=10)
    if version_chirho.strip() != "9.14.1":
        raise RuntimeError("the comparison needs GHC 9.14.1")
    header_chirho = (HERE_CHIRHO / "HeaderChirho.hs").read_text(encoding="utf-8")
    cases_chirho = (HERE_CHIRHO / "cases-chirho.tsv").read_text(encoding="utf-8")
    accepted_chirho = total_chirho = 0
    with tempfile.TemporaryDirectory(suffix="-signed-bodies-chirho") as tmp_chirho:
        work_chirho = Path(tmp_chirho)
        for number_chirho, row_chirho in enumerate(cases_chirho.splitlines(), start=1):
            if not row_chirho or row_chirho.startswith("#"):
                continue
            expected_chirho, _, ty_chirho, binders_chirho, rhs_chirho = row_chirho.split("\t")
            source_chirho = (
                f"{header_chirho}\nidentityChirho :: {ty_chirho}\n"
                f"identityChirho {binders_chirho} = {rhs_chirho}\n"
            )
            got_chirho = verdict_chirho(work_chirho, source_chirho)
            if got_chirho != expected_chirho:
                raise RuntimeError(f"row {number_chirho}, wanted {expected_chirho}, got {got_chirho}")
            total_chirho += 1
            accepted_chirho += got_chirho == "ok"
    if total_chirho == 0:
        raise RuntimeError("empty case list")
    print(f"GHC 9.14.1 matched {total_chirho} cases, {accepted_chirho} accepted, "
          f"{total_chirho - accepted_chirho} rejected")


if __name__ == "__main__":
    main_chirho()
