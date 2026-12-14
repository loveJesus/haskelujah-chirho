# For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)
"""Run Next on both complete, unconfigured typecheck directories. See README-chirho.md."""

import argparse
from collections import Counter
import hashlib
import json
from pathlib import Path
import re
import subprocess
import sys
import tempfile

sys.path.insert(0, str(Path(__file__).resolve().parent))
from compare_chirho import (ROOT_CHIRHO, classify_chirho, digest_chirho, original_check_chirho,
                            run_chirho, version_chirho)

# Sorted relative path, tab, source SHA-256, LF. Both inventories were compared by
# exact name and digest with the original November 6 per-file receipts.
AXES_CHIRHO = {
    "should_compile": ("ACCEPT", "9fe2f463fb6385b9c5e57009e663df07039ab39823b9269e776cf5f5634cc258"),
    "should_fail": ("REFUSAL", "941b1921fd4cf3b238a93856d43a243319045584095acd8273b68852770fd00c"),
}


# These are dependencies of a check (in particular T16275B), never extra cases.
BOOTS_CHIRHO = {
    "should_compile": "3899a22128b62f8dd657931b5cb125c2ec7f687f6782d6ed9c37f2e06d882ccc",
    "should_fail": "7ec16d59eae7cdea69c92325fdba243ab77607f16150648be3bbe7e7c5b46a6d",
}


def sources_chirho(root_chirho, pattern_chirho, expected_chirho):
    paths_chirho = sorted(root_chirho.rglob(pattern_chirho), key=lambda p_chirho: p_chirho.as_posix())
    hash_chirho = hashlib.sha256()
    files_chirho = []
    for path_chirho in paths_chirho:
        sha_chirho = digest_chirho(path_chirho)
        hash_chirho.update(f"{path_chirho.relative_to(root_chirho)}\t{sha_chirho}\n".encode())
        files_chirho.append((path_chirho, sha_chirho))
    if hash_chirho.hexdigest() != expected_chirho:
        raise ValueError(f"unexpected {root_chirho.name} {pattern_chirho} set or content")
    return files_chirho


def inventory_chirho():
    files_chirho = []
    for axis_chirho, (_, expected_chirho) in AXES_CHIRHO.items():
        root_chirho = ROOT_CHIRHO / "ghc-tests-chirho/typecheck-chirho" / axis_chirho
        sources_chirho(root_chirho, "*.hs-boot", BOOTS_CHIRHO[axis_chirho])
        for path_chirho, sha_chirho in sources_chirho(root_chirho, "*.hs", expected_chirho):
            files_chirho.append((axis_chirho, path_chirho, sha_chirho))
    return files_chirho


def check_chirho(binary_chirho, source_chirho):
    with tempfile.TemporaryDirectory(prefix="check-chirho-") as scratch_chirho:
        result_chirho = run_chirho(
            [binary_chirho, "check", source_chirho, "--pipeline", "next"],
            Path(scratch_chirho), isolated_chirho=True, cap_chirho=15, cwd_chirho=ROOT_CHIRHO)
    code_chirho, out_chirho, err_chirho = result_chirho
    verdict_chirho, detail_chirho = classify_chirho(source_chirho, result_chirho, True)
    return {
        "observed_chirho": verdict_chirho, "exit_chirho": code_chirho,
        "detail_chirho": detail_chirho,
        "stdout_chirho": out_chirho.decode(), "stderr_chirho": err_chirho.decode(),
    }


def measure_chirho(binary_chirho, output_chirho):
    binary_sha_chirho = digest_chirho(binary_chirho)
    inputs_chirho = inventory_chirho()
    counts_chirho = {axis_chirho: Counter() for axis_chirho in AXES_CHIRHO}
    unexpected_chirho = 0
    with output_chirho.open("x", encoding="utf-8") as report_chirho:
        for axis_chirho, source_chirho, sha_chirho in inputs_chirho:
            relative_chirho = str(source_chirho.relative_to(ROOT_CHIRHO))
            try:
                record_chirho = check_chirho(binary_chirho, source_chirho)
            except (OSError, ValueError, RuntimeError, subprocess.TimeoutExpired) as exc_chirho:
                raise SystemExit(f"incomplete at {relative_chirho}: {exc_chirho}") from exc_chirho
            record_chirho.update(source_chirho=relative_chirho, sha256_chirho=sha_chirho)
            print(json.dumps(record_chirho), file=report_chirho, flush=True)
            status_chirho = record_chirho["observed_chirho"]
            counts_chirho[axis_chirho][status_chirho] += 1
            if status_chirho not in ("UNSUPPORTED", AXES_CHIRHO[axis_chirho][0]):
                unexpected_chirho += 1
                print(relative_chirho, status_chirho, record_chirho["detail_chirho"][:140],
                      flush=True)
        if binary_sha_chirho != digest_chirho(binary_chirho) or inputs_chirho != inventory_chirho():
            raise SystemExit("executable or inputs changed")
        final_chirho = {
            "binary_chirho": binary_sha_chirho, "counts_chirho": counts_chirho,
            "unexpected_chirho": unexpected_chirho,
        }
        print(json.dumps(final_chirho), file=report_chirho)
        print(json.dumps(final_chirho))
    if unexpected_chirho:
        return 1
    return 2 if any(c_chirho["UNSUPPORTED"] for c_chirho in counts_chirho.values()) else 0


def answers_chirho(report_chirho, inputs_chirho):
    """Reconstruct every classification before selecting the cases to give GHC."""
    counts_chirho = {axis_chirho: Counter() for axis_chirho in AXES_CHIRHO}
    unexpected_chirho = 0
    selected_chirho = []
    with report_chirho.open(encoding="utf-8") as stream_chirho:
        for axis_chirho, source_chirho, sha_chirho in inputs_chirho:
            record_chirho = json.loads(stream_chirho.readline())
            if (record_chirho["source_chirho"] != str(source_chirho.relative_to(ROOT_CHIRHO))
                    or record_chirho["sha256_chirho"] != sha_chirho):
                raise ValueError(f"source, order or digest mismatch at {source_chirho}")
            outcome_chirho = (record_chirho["exit_chirho"], record_chirho["stdout_chirho"].encode(),
                              record_chirho["stderr_chirho"].encode())
            status_chirho, detail_chirho = classify_chirho(source_chirho, outcome_chirho, True)
            if (status_chirho, detail_chirho) != (
                    record_chirho["observed_chirho"], record_chirho["detail_chirho"]):
                raise ValueError(f"wrong verdict at {source_chirho}")
            counts_chirho[axis_chirho][status_chirho] += 1
            if status_chirho not in ("UNSUPPORTED", AXES_CHIRHO[axis_chirho][0]):
                unexpected_chirho += 1
            if status_chirho in ("ACCEPT", "REFUSAL"):
                selected_chirho.append((source_chirho, sha_chirho, status_chirho))
        final_chirho = json.loads(stream_chirho.readline())
        if (final_chirho["counts_chirho"] != counts_chirho
                or final_chirho["unexpected_chirho"] != unexpected_chirho
                or not re.fullmatch("[0-9a-f]{64}", final_chirho["binary_chirho"])
                or stream_chirho.read()):
            raise ValueError("inconsistent or extra report contents")
    return selected_chirho


def reference_chirho(binary_chirho, input_chirho, output_chirho):
    """Capture GHC's answers on originals for which Next gave a definite answer."""
    pins_chirho = digest_chirho(binary_chirho), digest_chirho(input_chirho)
    inputs_chirho = inventory_chirho()
    selected_chirho = answers_chirho(input_chirho, inputs_chirho)
    counts_chirho = Counter()
    with tempfile.TemporaryDirectory(prefix="reference-chirho-") as scratch_chirho:
        version_chirho(binary_chirho, Path(scratch_chirho))
        with output_chirho.open("x", encoding="utf-8") as report_chirho:
            for source_chirho, sha_chirho, next_chirho in selected_chirho:
                with tempfile.TemporaryDirectory(dir=scratch_chirho) as work_chirho:
                    code_chirho, out_chirho, err_chirho = original_check_chirho(
                        binary_chirho, source_chirho, Path(work_chirho))
                errors_chirho = re.findall(rb"error:\s*\[GHC-(\d+)\]", err_chirho)
                ghc_chirho = "UNCLASSIFIED"
                if code_chirho == 0 and not out_chirho and b"error:" not in err_chirho:
                    if not err_chirho or b"warning:" in err_chirho:
                        ghc_chirho = "ACCEPT"
                if (code_chirho == 1 and not out_chirho and errors_chirho
                        and len(errors_chirho) == err_chirho.count(b"error:")):
                    ghc_chirho = "REFUSAL"
                counts_chirho[next_chirho + "/" + ghc_chirho] += 1
                record_chirho = {
                    "source_chirho": str(source_chirho.relative_to(ROOT_CHIRHO)),
                    "sha256_chirho": sha_chirho, "next_chirho": next_chirho,
                    "ghc_chirho": ghc_chirho, "exit_chirho": code_chirho,
                    "stdout_chirho": out_chirho.decode(), "stderr_chirho": err_chirho.decode(),
                }
                print(json.dumps(record_chirho), file=report_chirho, flush=True)
                if next_chirho != ghc_chirho:
                    print(source_chirho.name, next_chirho, ghc_chirho, flush=True)
            if (pins_chirho != (digest_chirho(binary_chirho), digest_chirho(input_chirho))
                    or inputs_chirho != inventory_chirho()):
                raise SystemExit("changed reference inputs")
            final_chirho = {"binary_chirho": pins_chirho[0], "input_chirho": pins_chirho[1],
                            "counts_chirho": counts_chirho}
            print(json.dumps(final_chirho), file=report_chirho)
            print(json.dumps(final_chirho))
    return int(sum(counts_chirho[k_chirho] for k_chirho in
                   ("ACCEPT/ACCEPT", "REFUSAL/REFUSAL")) != len(selected_chirho))


if __name__ == "__main__":
    parser_chirho = argparse.ArgumentParser(description=__doc__)
    mode_chirho = parser_chirho.add_mutually_exclusive_group(required=True)
    mode_chirho.add_argument("--next-chirho", type=Path)
    mode_chirho.add_argument("--ghc-chirho", type=Path)
    parser_chirho.add_argument("--input-chirho", type=Path, help="complete Next report for GHC")
    parser_chirho.add_argument("--report-chirho", type=Path, required=True)
    args_chirho = parser_chirho.parse_args()
    if bool(args_chirho.ghc_chirho) != bool(args_chirho.input_chirho):
        parser_chirho.error("--ghc-chirho and --input-chirho must be specified together")
    if args_chirho.ghc_chirho:
        sys.exit(reference_chirho(args_chirho.ghc_chirho.absolute(), args_chirho.input_chirho,
                                  args_chirho.report_chirho))
    sys.exit(measure_chirho(args_chirho.next_chirho.absolute(), args_chirho.report_chirho))
