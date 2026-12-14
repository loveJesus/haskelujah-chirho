#!/usr/bin/env python3
# For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

"""Measure the Next CLI on the original check, run or sequencing programs.

See README-chirho.md. An expected unsupported diagnostic is a coverage gap.
"""

import argparse
from collections import Counter
import hashlib
import json
import os
from pathlib import Path
import re
import signal
import subprocess
import tempfile

HERE_CHIRHO = Path(__file__).resolve().parent
ROOT_CHIRHO = HERE_CHIRHO.parents[3]
FIXTURES_CHIRHO = ROOT_CHIRHO / (
    "crates/haskelujah-next-chirho/src/next_chirho/fixtures_chirho/io_sequencing_chirho"
)
GHC_FLAGS_CHIRHO = ("-v0", "-O0", "-fforce-recomp", "-fdiagnostics-color=never")
GHC_VERSION_CHIRHO = "9.14.1"
IO_MANIFEST_CHIRHO = "b82954155244eaf78b513acefc5c0e395b3ea24a82096f96d6823a1aff5cd399"


def digest_chirho(path_chirho):
    with path_chirho.open("rb") as file_chirho:
        return hashlib.file_digest(file_chirho, "sha256").hexdigest()


def cases_chirho():
    manifest_chirho = HERE_CHIRHO.parent / "io-sequencing-chirho" / "cases-chirho.jsonl"
    if digest_chirho(manifest_chirho) != IO_MANIFEST_CHIRHO:
        raise ValueError("sequencing answers changed")
    rows_chirho = [json.loads(line_chirho) for line_chirho in manifest_chirho.read_text().splitlines()]
    paths_chirho = [FIXTURES_CHIRHO / row_chirho["source_chirho"] for row_chirho in rows_chirho]
    if (len(set(paths_chirho)) != len(rows_chirho) or not rows_chirho
            or set(paths_chirho) != set(FIXTURES_CHIRHO.rglob("*.hs"))):
        raise ValueError("sequencing inventory differs from cases-chirho.jsonl")
    for path_chirho, row_chirho in zip(paths_chirho, rows_chirho, strict=True):
        if digest_chirho(path_chirho) != row_chirho["sha256_chirho"]:
            raise ValueError(f"changed input: {path_chirho}")
    return rows_chirho


def run_chirho(argv_chirho, scratch_chirho, *, isolated_chirho=False, stdin_chirho=b"",
               cap_chirho=10, cwd_chirho=None):
    env_chirho = {"LANG": "en_US.UTF-8", "LC_ALL": "en_US.UTF-8",
                  "TMPDIR": str(scratch_chirho), "HOME": str(scratch_chirho),
                  "PATH": str(scratch_chirho / "empty-path-chirho")
                  if isolated_chirho else os.environ["PATH"]}
    with subprocess.Popen(argv_chirho, cwd=cwd_chirho or scratch_chirho, env=env_chirho,
                          stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                          stderr=subprocess.PIPE, start_new_session=True) as child_chirho:
        try:
            out_chirho, err_chirho = child_chirho.communicate(stdin_chirho, timeout=cap_chirho)
        except subprocess.TimeoutExpired:
            if child_chirho.returncode is None:
                try:
                    os.killpg(child_chirho.pid, signal.SIGKILL)
                except ProcessLookupError:
                    pass
            child_chirho.communicate()
            raise
        if child_chirho.returncode < 0:
            raise RuntimeError(f"signal {-child_chirho.returncode} in {argv_chirho[0]}")
        return child_chirho.returncode, out_chirho, err_chirho


def require_chirho(ok_chirho, result_chirho):
    if not ok_chirho:
        code_chirho, stdout_chirho, stderr_chirho = result_chirho
        raise ValueError(f"rc {code_chirho}, stdout {stdout_chirho[:180]!r}, "
                         f"stderr {stderr_chirho[:520]!r}")


def version_chirho(binary_chirho, work_chirho):
    result_chirho = run_chirho([binary_chirho, "--numeric-version"], work_chirho)
    require_chirho(result_chirho == (0, (GHC_VERSION_CHIRHO + "\n").encode(), b""), result_chirho)


def ghc_case_chirho(binary_chirho, source_chirho, row_chirho, work_chirho, *, original_chirho=False):
    executable_chirho = work_chirho / "program-chirho"
    flags_chirho = GHC_FLAGS_CHIRHO
    cap_chirho = 120 if original_chirho else 10
    if original_chirho:
        flags_chirho = ("-O2", "-v0", "-fforce-recomp", "-fdiagnostics-color=never",
                        "-i" + str(source_chirho.parent))
    result_chirho = run_chirho([
        binary_chirho, *flags_chirho, "-outputdir", work_chirho,
        "-stubdir", work_chirho, "-tmpdir", work_chirho,
        "-o", executable_chirho, source_chirho,
    ], work_chirho, cap_chirho=cap_chirho)
    code_chirho, out_chirho, err_chirho = result_chirho
    if not original_chirho and row_chirho["run_chirho"] is None:
        codes_chirho = sorted(diagnostic_chirho.decode() for diagnostic_chirho in
                              re.findall(rb"error:\s*\[GHC-(\d+)\]", err_chirho))
        require_chirho(code_chirho == 1 and not out_chirho and codes_chirho
                       and codes_chirho == row_chirho["ghc_errors_chirho"]
                       and err_chirho.count(b"error:") == len(codes_chirho)
                       and b"warning:" not in err_chirho, result_chirho)
        return "RefusedChirho", ",".join(codes_chirho)
    require_chirho(result_chirho == (0, b"", b""), result_chirho)
    result_chirho = run_chirho([executable_chirho], work_chirho, isolated_chirho=True,
                               stdin_chirho=row_chirho.get("stdin_chirho", "").encode(),
                               cap_chirho=cap_chirho)
    if original_chirho:
        require_chirho(result_chirho == (row_chirho["exit_chirho"],
                                        row_chirho["stdout_chirho"].encode(), b""), result_chirho)
        return "MATCH", ""
    code_chirho, out_chirho, err_chirho = result_chirho
    failure_chirho = row_chirho["exception_chirho"]
    require_chirho(code_chirho == row_chirho["run_chirho"]
                   and out_chirho == row_chirho["stdout_chirho"].encode()
                   and (failure_chirho.encode() in err_chirho if failure_chirho else not err_chirho),
                   result_chirho)
    return ("ExecutionChirho" if failure_chirho else "SuccessChirho"), ""


def next_case_chirho(binary_chirho, source_chirho, row_chirho, work_chirho):
    result_chirho = run_chirho([binary_chirho, "run", source_chirho, "--pipeline", "next"],
                               work_chirho, isolated_chirho=True)
    code_chirho, out_chirho, err_chirho = result_chirho
    kind_chirho = row_chirho["next_chirho"]
    output_chirho = row_chirho["stdout_chirho"].encode()
    if kind_chirho == "SuccessChirho":
        require_chirho(result_chirho == (0, output_chirho, b""), result_chirho)
    else:
        unsupported_chirho = kind_chirho == "UnsupportedChirho"
        prefix_chirho = f"{source_chirho}: next[{kind_chirho}]: ".encode()
        detail_chirho = err_chirho.removeprefix(prefix_chirho).strip()
        require_chirho(code_chirho == (64 if unsupported_chirho else 1)
                       and err_chirho.startswith(prefix_chirho) and detail_chirho
                       and (kind_chirho != "ExecutionChirho" or (
                           row_chirho["exception_chirho"] == "Non-exhaustive patterns"
                           and detail_chirho.startswith(b"no matching alternative for tag ")))
                       and out_chirho == (b"" if unsupported_chirho else output_chirho),
                       result_chirho)
    return kind_chirho, ""


def compare_chirho(binary_chirho, ghc_chirho, original_chirho=False):
    before_chirho = digest_chirho(binary_chirho)
    get_rows_chirho = (lambda: originals_chirho("runs")) if original_chirho else cases_chirho
    parent_chirho = ROOT_CHIRHO if original_chirho else FIXTURES_CHIRHO
    rows_chirho = get_rows_chirho()
    runner_chirho = ghc_case_chirho if ghc_chirho else next_case_chirho
    options_chirho = {"original_chirho": True} if original_chirho else {}
    counts_chirho = Counter()
    os.umask(0o077)
    with tempfile.TemporaryDirectory(prefix="io-sequencing-chirho-") as directory_chirho:
        root_chirho = Path(directory_chirho)
        if ghc_chirho:
            version_chirho(binary_chirho, root_chirho)
        for row_chirho in rows_chirho:
            source_chirho = parent_chirho / row_chirho["source_chirho"]
            with tempfile.TemporaryDirectory(dir=root_chirho) as temp_chirho:
                try:
                    kind_chirho, detail_chirho = runner_chirho(
                        binary_chirho, source_chirho, row_chirho, Path(temp_chirho), **options_chirho)
                except (ValueError, RuntimeError, subprocess.TimeoutExpired) as error_chirho:
                    raise SystemExit(f"{source_chirho.name}: {error_chirho}") from error_chirho
                print(row_chirho["source_chirho"], kind_chirho, detail_chirho, flush=True)
                counts_chirho[kind_chirho] += 1
    if before_chirho != digest_chirho(binary_chirho) or rows_chirho != get_rows_chirho():
        raise SystemExit("executable or inputs changed during comparison")
    print(before_chirho, dict(counts_chirho))


MANIFESTS_CHIRHO = {
    "checks": "73c040db40a2b7b4888e3d3f418f539ebaae304006b866e6d93400654f37cd95",
    "runs": "a9d00becd6103db74a60ada93627a1c89b0167f7fae17925d9bb69574ed3ebf3",
}


def originals_chirho(group_chirho):
    file_chirho = HERE_CHIRHO / f"{group_chirho}-chirho.jsonl"
    if digest_chirho(file_chirho) != MANIFESTS_CHIRHO[group_chirho]:
        raise ValueError(f"changed first-slice manifest {group_chirho}")
    rows_chirho = [json.loads(line_chirho) for line_chirho in file_chirho.read_text().splitlines()]
    for row_chirho in rows_chirho:
        source_chirho = ROOT_CHIRHO / row_chirho["source_chirho"]
        if digest_chirho(source_chirho) != row_chirho["sha256_chirho"]:
            raise ValueError(f"changed original: {source_chirho}")
    return rows_chirho


def classify_chirho(source_chirho, result_chirho, checking_chirho):
    code_chirho, out_chirho, err_chirho = result_chirho
    if code_chirho == 0:
        if err_chirho or (checking_chirho and out_chirho != f"next: checked {source_chirho}\n".encode()):
            raise ValueError("unrecognized success output")
        return ("ACCEPT" if checking_chirho else "RAN"), ""
    prefix_chirho = str(source_chirho).encode() + b": next["
    if not err_chirho.startswith(prefix_chirho):
        raise ValueError(f"unclassified exit {code_chirho}: {err_chirho[:250]!r}")
    tag_chirho, separator_chirho, message_chirho = err_chirho[len(prefix_chirho):].partition(b"]: ")
    if not separator_chirho or not message_chirho.strip() or (checking_chirho and out_chirho):
        raise ValueError("malformed diagnostic")
    allowed_chirho = {
        b"InvalidChirho": ("REFUSAL", 1),
        b"TypeChirho": ("REFUSAL", 1),
        b"UnsupportedChirho": ("UNSUPPORTED", 64),
        b"ExecutionChirho": ("EXCEPTION", 1),
        b"ResourceChirho": ("RESOURCE", 75),
    }
    if tag_chirho not in allowed_chirho or (checking_chirho and tag_chirho == b"ExecutionChirho"):
        raise ValueError(f"unknown diagnostic category {tag_chirho!r}")
    verdict_chirho, status_chirho = allowed_chirho[tag_chirho]
    if code_chirho != (1 if checking_chirho else status_chirho):
        raise ValueError(f"unexpected {tag_chirho!r} status {code_chirho}")
    detail_chirho = message_chirho.decode().strip().replace(str(ROOT_CHIRHO) + "/", "")
    return verdict_chirho, detail_chirho


def observation_chirho(binary_chirho, checking_chirho, row_chirho, scratch_chirho):
    source_chirho = ROOT_CHIRHO / row_chirho["source_chirho"]
    command_chirho = "check" if checking_chirho else "run"
    outcome_chirho = run_chirho(
        [binary_chirho, command_chirho, source_chirho, "--pipeline", "next"],
        scratch_chirho, isolated_chirho=True, cap_chirho=15 if checking_chirho else 120,
        cwd_chirho=ROOT_CHIRHO if checking_chirho else scratch_chirho,
        stdin_chirho=row_chirho.get("stdin_chirho", "").encode(),
    )
    verdict_chirho, detail_chirho = classify_chirho(source_chirho, outcome_chirho, checking_chirho)
    result_chirho = {
        "source_chirho": row_chirho["source_chirho"], "observed_chirho": verdict_chirho,
        "exit_chirho": outcome_chirho[0], "detail_chirho": detail_chirho,
    }
    if checking_chirho:
        result_chirho["moved_chirho"] = verdict_chirho != row_chirho["prior_chirho"]
    else:
        result_chirho["stdout_chirho"] = outcome_chirho[1].decode()
        if verdict_chirho == "RAN":
            equal_chirho = outcome_chirho == (row_chirho["exit_chirho"],
                                               row_chirho["stdout_chirho"].encode(), b"")
            result_chirho["observed_chirho"] = "MATCH" if equal_chirho else "DIFFERENT"
    return result_chirho


def measure_chirho(binary_chirho, group_chirho, output_chirho):
    before_chirho = digest_chirho(binary_chirho)
    rows_chirho = originals_chirho(group_chirho)
    checking_chirho = group_chirho == "checks"
    counts_chirho = Counter()
    movers_chirho = []
    with output_chirho.open("x", encoding="utf-8") as report_chirho:
        for row_chirho in rows_chirho:
            with tempfile.TemporaryDirectory(prefix="next-chirho-") as scratch_chirho:
                try:
                    result_chirho = observation_chirho(
                        binary_chirho, checking_chirho, row_chirho, Path(scratch_chirho))
                except (ValueError, RuntimeError, subprocess.TimeoutExpired) as error_chirho:
                    raise SystemExit(f"{row_chirho['source_chirho']}: {error_chirho}") from error_chirho
            print(json.dumps(result_chirho), file=report_chirho, flush=True)
            status_chirho = result_chirho["observed_chirho"]
            counts_chirho[status_chirho] += 1
            if result_chirho.get("moved_chirho"):
                movers_chirho.append(row_chirho["source_chirho"])
            if not checking_chirho or result_chirho.get("moved_chirho"):
                print(row_chirho["source_chirho"], status_chirho, result_chirho["detail_chirho"][:160],
                      flush=True)
        if before_chirho != digest_chirho(binary_chirho) or rows_chirho != originals_chirho(group_chirho):
            raise SystemExit("executable or inputs changed during comparison")
        final_chirho = {
            "manifest_chirho": MANIFESTS_CHIRHO[group_chirho],
            "binary_chirho": before_chirho, "counts_chirho": dict(counts_chirho),
            "movers_chirho": movers_chirho,
        }
        print(json.dumps(final_chirho), file=report_chirho)
        print(json.dumps(final_chirho))
    recognized_chirho = {"ACCEPT", "REFUSAL"} if checking_chirho else {"MATCH"}
    if set(counts_chirho) - (recognized_chirho | {"UNSUPPORTED"}):
        return 1
    if movers_chirho or counts_chirho["UNSUPPORTED"]:
        return 2
    return 0


def changed_checks_chirho(report_chirho, rows_chirho):
    """Only select programs in our own pinned inventory, in that order."""
    results_chirho = [json.loads(line_chirho) for line_chirho in report_chirho.read_text().splitlines()]
    if len(results_chirho) != len(rows_chirho) + 1:
        raise ValueError("incomplete check report")
    footer_chirho = results_chirho.pop()
    selected_chirho = []
    counts_chirho = Counter()
    for row_chirho, observation_chirho in zip(rows_chirho, results_chirho, strict=True):
        verdict_chirho = observation_chirho["observed_chirho"]
        moved_chirho = row_chirho["prior_chirho"] != verdict_chirho
        source_chirho = row_chirho["source_chirho"]
        if (source_chirho != observation_chirho["source_chirho"]
                or observation_chirho["moved_chirho"] is not moved_chirho
                or verdict_chirho not in {"ACCEPT", "REFUSAL", "UNSUPPORTED"}
                or observation_chirho["exit_chirho"] != (0 if verdict_chirho == "ACCEPT" else 1)):
            raise ValueError(f"inconsistent check report at {source_chirho}")
        if moved_chirho:
            selected_chirho.append((ROOT_CHIRHO / source_chirho, verdict_chirho))
        counts_chirho[verdict_chirho] += 1
    if (footer_chirho["manifest_chirho"] != MANIFESTS_CHIRHO["checks"]
            or not re.fullmatch("[a-f0-9]{64}", footer_chirho["binary_chirho"])
            or footer_chirho["counts_chirho"] != counts_chirho
            or footer_chirho["movers_chirho"] != [
                str(path_chirho.relative_to(ROOT_CHIRHO)) for path_chirho, _ in selected_chirho]):
        raise ValueError("invalid check report footer")
    return selected_chirho


def original_check_chirho(binary_chirho, source_chirho, work_chirho):
    return run_chirho([
        binary_chirho, "-v0", "-fforce-recomp", "-fno-code", "-fdiagnostics-color=never",
        "-i" + str(source_chirho.parent), "-outputdir", work_chirho,
        "-stubdir", work_chirho, "-tmpdir", work_chirho, source_chirho,
    ], Path(work_chirho), cap_chirho=30)


def adjudicate_chirho(binary_chirho, report_chirho):
    before_chirho = digest_chirho(binary_chirho), digest_chirho(report_chirho)
    rows_chirho = originals_chirho("checks")
    changed_chirho = changed_checks_chirho(report_chirho, rows_chirho)
    disagreements_chirho = 0
    with tempfile.TemporaryDirectory(prefix="next-checks-chirho-") as scratch_chirho:
        version_chirho(binary_chirho, Path(scratch_chirho))
        for source_chirho, verdict_chirho in changed_chirho:
            with tempfile.TemporaryDirectory(dir=scratch_chirho) as work_chirho:
                result_chirho = original_check_chirho(binary_chirho, source_chirho, work_chirho)
            code_chirho, out_chirho, err_chirho = result_chirho
            diagnostics_chirho = re.findall(rb"error:\s*\[GHC-(\d+)\]", err_chirho)
            if result_chirho == (0, b"", b""):
                ghc_chirho = "ACCEPT"
            elif (code_chirho == 1 and not out_chirho and diagnostics_chirho
                  and len(diagnostics_chirho) == err_chirho.count(b"error:")
                  and b"warning:" not in err_chirho):
                ghc_chirho = "REFUSAL"
            else:
                raise ValueError(f"{source_chirho.name}: unexpected GHC result {result_chirho!r}")
            print(source_chirho.relative_to(ROOT_CHIRHO), "Next", verdict_chirho,
                  "GHC", ghc_chirho, *[item_chirho.decode() for item_chirho in diagnostics_chirho])
            disagreements_chirho += ghc_chirho != verdict_chirho
    if (before_chirho != (digest_chirho(binary_chirho), digest_chirho(report_chirho))
            or rows_chirho != originals_chirho("checks")):
        raise ValueError("inputs changed during adjudication")
    print("GHC", before_chirho[0], "report", before_chirho[1],
          "changes", len(changed_chirho), "disagreements", disagreements_chirho)
    return int(disagreements_chirho != 0)


def main_chirho():
    parser_chirho = argparse.ArgumentParser(description=__doc__)
    group_chirho = parser_chirho.add_mutually_exclusive_group(required=True)
    group_chirho.add_argument("--ghc-chirho", type=Path, help="verify answers or changed checks with GHC")
    group_chirho.add_argument("--next-chirho", type=Path, help="built haskelujah executable")
    parser_chirho.add_argument("--set-chirho", choices=["io", "checks", "runs"], default="io")
    parser_chirho.add_argument("--report-chirho", type=Path, help="Next writes a new JSONL report, GHC reads a checks report")
    args_chirho = parser_chirho.parse_args()
    binary_chirho = (args_chirho.ghc_chirho or args_chirho.next_chirho).absolute()
    os.umask(0o077)
    if args_chirho.set_chirho == "io" or (args_chirho.ghc_chirho and args_chirho.set_chirho == "runs"):
        if args_chirho.report_chirho:
            parser_chirho.error("IO and reference results go to stdout")
        compare_chirho(binary_chirho, args_chirho.ghc_chirho is not None,
                       args_chirho.set_chirho == "runs")
        return 0
    if args_chirho.ghc_chirho and args_chirho.report_chirho:
        return adjudicate_chirho(binary_chirho, args_chirho.report_chirho)
    if not args_chirho.next_chirho or not args_chirho.report_chirho:
        parser_chirho.error("Next checks and runs require --next-chirho and --report-chirho")
    return measure_chirho(binary_chirho, args_chirho.set_chirho, args_chirho.report_chirho)


if __name__ == "__main__":
    raise SystemExit(main_chirho())
