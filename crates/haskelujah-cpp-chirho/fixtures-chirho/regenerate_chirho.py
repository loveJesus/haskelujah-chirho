#!/usr/bin/env python3
# For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)
"""Writes NAME.expected beside every NAME.in from what the local clang prints.

Each NAME.in is preprocessed the way GHC 9.14.1 runs clang for a Haskell source
(FLAGS_CHIRHO), from inside its own directory. When NAME.args exists, its lines are added
as command-line words, one word per line; the Rust test understands -DNAME, -DNAME=VALUE,
-I<directory> and -include followed by a file name on the next line.

The expected text is what clang prints after the line marker that returns to the main
file, `# 1 "NAME.in" 2`. Everything before it is clang's own preamble.

    regenerate_chirho.py            rewrite every NAME.expected
    regenerate_chirho.py --check    compare instead, and fail on any difference

The committed files were written by Apple clang 21.0.0 (clang-2100.3.34.2). Another clang
may print differently, and --check is how to find out. A fixture clang reports an error
for is refused: inputs that must fail are tested in src/tests_chirho/errors_chirho.rs.

workflow: next-pipeline-chirho/preprocessor-chirho
"""

import pathlib as pathlib_chirho
import subprocess as subprocess_chirho
import sys as sys_chirho

FLAGS_CHIRHO = [
    "-E",
    "-undef",
    "-traditional",
    "-Wno-invalid-pp-token",
    "-Wno-unicode",
    "-Wno-trigraphs",
    "-I.",
]
LANGUAGE_FLAGS_CHIRHO = ["-x", "assembler-with-cpp"]


def expected_chirho(input_path_chirho: pathlib_chirho.Path) -> bytes:
    """Runs clang on one fixture and returns its output for the main file."""
    args_path_chirho = input_path_chirho.with_suffix(".args")
    extra_chirho = []
    if args_path_chirho.exists():
        extra_chirho = [
            word_chirho
            for word_chirho in args_path_chirho.read_text(encoding="utf-8").split("\n")
            if word_chirho
        ]
    command_chirho = [
        "clang",
        *FLAGS_CHIRHO,
        *extra_chirho,
        *LANGUAGE_FLAGS_CHIRHO,
        input_path_chirho.name,
    ]
    result_chirho = subprocess_chirho.run(
        command_chirho, cwd=input_path_chirho.parent, capture_output=True, check=False
    )
    if result_chirho.returncode != 0:
        sys_chirho.stderr.buffer.write(result_chirho.stderr)
        raise SystemExit(f"clang failed on {input_path_chirho}")
    marker_chirho = b'# 1 "' + input_path_chirho.name.encode("utf-8") + b'" 2\n'
    start_chirho = result_chirho.stdout.find(marker_chirho)
    if start_chirho < 0:
        raise SystemExit(f"clang printed no return to the main file for {input_path_chirho}")
    return result_chirho.stdout[start_chirho + len(marker_chirho) :]


def main_chirho() -> int:
    check_chirho = sys_chirho.argv[1:] == ["--check"]
    if sys_chirho.argv[1:] and not check_chirho:
        raise SystemExit(__doc__)
    root_chirho = pathlib_chirho.Path(__file__).resolve().parent
    version_chirho = subprocess_chirho.run(
        ["clang", "--version"], capture_output=True, check=True, text=True
    ).stdout.splitlines()[0]
    print(version_chirho)
    different_chirho = 0
    inputs_chirho = sorted(root_chirho.glob("*/*.in"))
    for input_path_chirho in inputs_chirho:
        expected_path_chirho = input_path_chirho.with_suffix(".expected")
        fresh_chirho = expected_chirho(input_path_chirho)
        current_chirho = expected_path_chirho.read_bytes() if expected_path_chirho.exists() else None
        if fresh_chirho == current_chirho:
            continue
        different_chirho += 1
        print(f"differs: {expected_path_chirho.relative_to(root_chirho)}")
        if not check_chirho:
            expected_path_chirho.write_bytes(fresh_chirho)
    verb_chirho = "differ" if check_chirho else "rewritten"
    print(f"{len(inputs_chirho)} fixtures, {different_chirho} {verb_chirho}")
    return 1 if check_chirho and different_chirho else 0


if __name__ == "__main__":
    raise SystemExit(main_chirho())
