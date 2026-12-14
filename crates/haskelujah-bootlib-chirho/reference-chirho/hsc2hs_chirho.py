#!/usr/bin/env python3
# For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)
"""Measures hsc2hs typing mode against the hsc2hs of GHC 9.14.1, and keeps what the tests
without GHC compare with.

Every `.hsc` file of the vendored libraries, and every control in `hsc-controls-chirho/`, is
given to the installed hsc2hs twice, from its library's directory (the controls' own for a
control, with ghc-internal's flags), with the flags Hadrian gives hsc2hs in a native build: `--cross-safe`,
the include directories, the package's `cpp-options`, the C compiler's flags as `ghc --info`
gives them, and the target's `_HOST_ARCH`, `_HOST_OS` and `__GLASGOW_HASKELL__`. The first
run uses GHC's own template. The second uses a template that marks each value instead of
printing it. From the marked output come two texts: GHC's output, each mark replaced by the
value in the form GHC's template prints, which must be the first run's output byte for
byte; and the output typing mode must write, each mark replaced by its placeholder.

Cabal's `cabal_macros.h` and Hadrian's warning flags are left out: they define no name a
condition of these files tests, which the typing-mode tests enforce for themselves.

The names typing mode relies on are those a conditional tests, in a `.hsc` file or in a
generated configure header, which typing mode runs as they are written. The run fails when
the C compiler defines one of them by itself, beyond the command line: typing mode does not
model the compiler's own macros. The headers the files include that are not vendored are
measured too. Each is one of GHC's installed runtime headers, a header of the SDK, or
absent. A runtime header is configured when it brings in GHC's configuration (`ghcconfig.h`)
itself. For every tested name, configured or not, each header's change is kept: what it
defines or leaves undefined that was otherwise before it. A runtime header is measured after the
configuration, a system header both alone and after the configuration or `HsBaseConfig.h`,
which must agree. Typing mode's stand-ins for those headers must make exactly these changes.

Kept beside this script, holding nothing of this machine but the versions of its compiler
and SDK:

    hsc2hs-9.14.1-aarch64-darwin-chirho.txt

    cc VERSION                    the first line of the C compiler's `--version`
    sdk VERSION
    options PACKAGE WORD...       the package's cpp-options as passed
    measured NAME                 a tested name no configure header or option settles,
                                  and no platform macro of GHC's
    header NAME KIND              runtime [configured], system or absent
    define HEADER NAME [VALUE]    the header defines the name so
    undefine HEADER NAME          the header leaves the name undefined
    written LABEL TYPING GHC N    SHA-256 of both outputs, and the number of values
    value KIND NUMBER             N of them after their written line, in output order
    refused LABEL FILE:LINE       hsc2hs stopped there

    hsc2hs_chirho.py [--hsc2hs hsc2hs] [--ghc ghc] [--ghc-pkg ghc-pkg] [--keep DIR] [--write]

Without `--write` the run fails when the kept file is not what hsc2hs gives now. With
`--write` it is written, and only if every marked output agrees with GHC's. `--keep`
receives both outputs of every file.

workflow: next-pipeline-chirho/sources-chirho/hsc2hs-chirho
"""

import argparse as argparse_chirho
import hashlib as hashlib_chirho
import pathlib as pathlib_chirho
import re as re_chirho
import subprocess as subprocess_chirho
import sys as sys_chirho
import tempfile as tempfile_chirho

CRATE_CHIRHO = pathlib_chirho.Path(__file__).resolve().parent.parent
VENDOR_CHIRHO = CRATE_CHIRHO / "vendor-chirho"
LIBRARIES_CHIRHO = VENDOR_CHIRHO / "ghc-9.14.1" / "libraries"
GENERATED_CHIRHO = VENDOR_CHIRHO / "ghc-9.14.1-aarch64-apple-darwin"
KEPT_CHIRHO = CRATE_CHIRHO / "reference-chirho" / "hsc2hs-9.14.1-aarch64-darwin-chirho.txt"
CONTROLS_CHIRHO = CRATE_CHIRHO / "reference-chirho" / "hsc-controls-chirho"
# The package whose flags the controls are given with.
CONTROL_PACKAGE_CHIRHO = "ghc-internal"
# GHC's template, which the marked one is made from (`utils/hsc2hs/data/template-hsc.h`).
TEMPLATE_SHA256_CHIRHO = "5e15f274e9e279d70b5d76266c01dcea9150f8bce0e1fe17f001863830acd0f3"
TARGET_MACROS_CHIRHO = ["-Daarch64_HOST_ARCH=1", "-Ddarwin_HOST_OS=1", "-D__GLASGOW_HASKELL__=914"]
# The packages with `.hsc` files, and their `cpp-options` for this target: ghc-internal is
# planned with the native bignum backend (`GHC_INTERNAL_FLAGS_CHIRHO`).
CPP_OPTIONS_CHIRHO = {"ghc-internal": ["-DBIGNUM_NATIVE"], "base": []}

MARK_CHIRHO = re_chirho.compile(rb"\x1e([a-z]+) (-?[0-9]+)\x1f")
PLACEHOLDERS_CHIRHO = {
    "const": b"0",
    "size": b"(0)",
    "alignment": b"0",
    "offset": b"(0)",
    "peek": b"(\\hsc_ptr -> peekByteOff hsc_ptr 0)",
    "poke": b"(\\hsc_ptr -> pokeByteOff hsc_ptr 0)",
    "ptr": b"(\\hsc_ptr -> hsc_ptr `plusPtr` 0)",
    "enum": b"0",
}

# Appended to GHC's template: every value macro prints a mark in place of the value.
MARKED_MACROS_CHIRHO = r"""
#undef hsc_const
#define hsc_const(x...) \
    if ((x) < 0) hsc_printf ("\036const %lld\037", (long long)(x)); \
    else hsc_printf ("\036const %llu\037", (unsigned long long)(x));
#undef hsc_size
#define hsc_size(t...) hsc_printf ("\036size %ld\037", (long) sizeof(t));
#undef hsc_alignment
#define hsc_alignment(x...) \
  do { struct __anon_x__ { char a; x b; }; \
    hsc_printf ("\036alignment %lu\037", (unsigned long) offsetof (struct __anon_x__, b)); \
  } while (0)
#undef hsc_offset
#define hsc_offset(t, f) hsc_printf ("\036offset %ld\037", (long) offsetof (t, f));
#undef hsc_peek
#define hsc_peek(t, f) hsc_printf ("\036peek %ld\037", (long) offsetof (t, f));
#undef hsc_poke
#define hsc_poke(t, f) hsc_printf ("\036poke %ld\037", (long) offsetof (t, f));
#undef hsc_ptr
#define hsc_ptr(t, f) hsc_printf ("\036ptr %ld\037", (long) offsetof (t, f));
#undef hsc_enum
#define hsc_enum(t, f, print_name, x) \
    print_name; hsc_printf (" :: %s\n", #t); print_name; hsc_printf (" = %s ", #f); \
    if ((x) < 0) hsc_printf ("\036enum %lld\037\n", (long long)(x)); \
    else hsc_printf ("\036enum %llu\037\n", (unsigned long long)(x));
"""


def ghc_form_chirho(kind_chirho, number_chirho):
    """The text GHC's template prints for a value."""
    if kind_chirho in ("size", "offset"):
        return b"(%d)" % number_chirho
    if kind_chirho in ("peek", "poke"):
        return b"(\\hsc_ptr -> %sByteOff hsc_ptr %d)" % (kind_chirho.encode(), number_chirho)
    if kind_chirho == "ptr":
        return b"(\\hsc_ptr -> hsc_ptr `plusPtr` %d)" % number_chirho
    if kind_chirho == "enum" and number_chirho < 0:
        return b"(%d)" % number_chirho
    return b"%d" % number_chirho


def run_chirho(command_chirho, cwd_chirho=None, stdin_chirho=None):
    return subprocess_chirho.run(
        command_chirho, cwd=cwd_chirho, input=stdin_chirho, capture_output=True, check=False
    )


def output_of_chirho(command_chirho):
    result_chirho = run_chirho(command_chirho)
    if result_chirho.returncode != 0:
        sys_chirho.exit(f"{command_chirho[0]} failed: {result_chirho.stderr.decode(errors='replace')}")
    return result_chirho.stdout.decode().strip()


def include_directories_chirho(installed_rts_chirho):
    """The `-I` directories of both packages' runs, as the plan lists them, with GHC's
    installed runtime headers last for the headers that are not vendored."""
    return [
        LIBRARIES_CHIRHO / "ghc-internal" / "include",
        GENERATED_CHIRHO / "ghc-internal" / "include",
        VENDOR_CHIRHO / "ghc-9.14.1" / "rts" / "include",
        GENERATED_CHIRHO / "rts" / "include",
        installed_rts_chirho,
    ]


def hsc_files_chirho():
    """Every vendored `.hsc` file as its package and its path in the package, sorted."""
    files_chirho = []
    for package_chirho in sorted(CPP_OPTIONS_CHIRHO):
        root_chirho = LIBRARIES_CHIRHO / package_chirho
        for path_chirho in sorted(root_chirho.rglob("*.hsc")):
            files_chirho.append((package_chirho, path_chirho.relative_to(root_chirho).as_posix()))
    return files_chirho


def runs_chirho():
    """What hsc2hs is given: each vendored `.hsc` file from its library's directory under
    its path there, then each control from the controls' directory under its own name, as
    a source of CONTROL_PACKAGE_CHIRHO. The controls test no name the measurement counts."""
    runs_chirho = [
        (f"libraries/{package_chirho}/{path_chirho}", package_chirho, LIBRARIES_CHIRHO / package_chirho, path_chirho)
        for package_chirho, path_chirho in hsc_files_chirho()
    ]
    runs_chirho.extend(
        (f"{CONTROLS_CHIRHO.name}/{path_chirho.name}", CONTROL_PACKAGE_CHIRHO, CONTROLS_CHIRHO, path_chirho.name)
        for path_chirho in sorted(CONTROLS_CHIRHO.glob("*.hsc"))
    )
    return runs_chirho


def stopped_at_chirho(stderr_chirho):
    """Where hsc2hs or its C compiler stopped: the file and line of the first error, as
    `FILE:LINE[:COLUMN]: ... error`, `FILE:LINE:COLUMN: ... expected` or hsc2hs's
    `FILE:LINE directive ... not safe`."""
    for line_chirho in stderr_chirho.splitlines():
        found_chirho = re_chirho.match(r"(?:error: )?(\S+?):(-?[0-9]+)(?::[0-9]+)?:? (.*)$", line_chirho)
        if found_chirho and re_chirho.search(r"error|expected|not safe", found_chirho.group(3)):
            return f"{pathlib_chirho.PurePosixPath(found_chirho.group(1)).name}:{found_chirho.group(2)}"
    return "unknown:0"


def hsc2hs_chirho(arguments_chirho, flags_chirho, template_chirho, package_chirho, cwd_chirho, path_chirho, out_chirho):
    command_chirho = [
        arguments_chirho.hsc2hs,
        "--cross-safe",
        f"--cc={flags_chirho['cc']}",
        f"--ld={flags_chirho['cc']}",
        f"--template={template_chirho}",
        *[f"--cflag={flag_chirho}" for flag_chirho in flags_chirho["cflags"]],
        *[f"--cflag=-I{directory_chirho}" for directory_chirho in flags_chirho["includes"]],
        *[f"--cflag={option_chirho}" for option_chirho in CPP_OPTIONS_CHIRHO[package_chirho]],
        *[f"--lflag={flag_chirho}" for flag_chirho in flags_chirho["lflags"]],
        *[f"--cflag={macro_chirho}" for macro_chirho in TARGET_MACROS_CHIRHO],
        path_chirho,
        "-o",
        str(out_chirho),
    ]
    result_chirho = run_chirho(command_chirho, cwd_chirho=cwd_chirho)
    if result_chirho.returncode != 0:
        return None, result_chirho.stderr.decode(errors="replace") + result_chirho.stdout.decode(errors="replace")
    return out_chirho.read_bytes(), ""


def condition_names_chirho():
    """Every name a conditional of a vendored `.hsc` file tests, and every header one
    includes, from the directives at the start of a line, which is where they all are. A
    backslash before a newline joins the lines, as it does in a directive of hsc2hs."""
    names_chirho, headers_chirho = set(), set()
    for package_chirho, path_chirho in hsc_files_chirho():
        text_chirho = (LIBRARIES_CHIRHO / package_chirho / path_chirho).read_text(encoding="latin-1")
        for line_chirho in text_chirho.replace("\\\n", "").splitlines():
            found_chirho = re_chirho.match(r"\s*#\s*(if|ifdef|ifndef|elif|include)\b\s*(.*)$", line_chirho)
            if not found_chirho:
                continue
            key_chirho, argument_chirho = found_chirho.groups()
            argument_chirho = re_chirho.sub(r"/\*.*?\*/|//.*$", " ", argument_chirho)
            if key_chirho == "include":
                header_chirho = re_chirho.match(r'\s*[<"]([^>"]+)[>"]', argument_chirho)
                if header_chirho:
                    headers_chirho.add(header_chirho.group(1))
                continue
            for name_chirho in re_chirho.findall(r"\b[A-Za-z_][A-Za-z0-9_]*\b", argument_chirho):
                if name_chirho != "defined":
                    names_chirho.add(name_chirho)
    return names_chirho, headers_chirho


def configured_names_chirho():
    """The names the generated configure headers define or list as undefined, and the
    names their own conditionals test."""
    names_chirho, tested_chirho = set(), set()
    for path_chirho in GENERATED_CHIRHO.rglob("*.h"):
        for line_chirho in path_chirho.read_text().splitlines():
            found_chirho = re_chirho.match(
                r"\s*(?:#\s*define|/\*\s*#\s*undef)\s+([A-Za-z_][A-Za-z0-9_]*)", line_chirho
            )
            if found_chirho:
                names_chirho.add(found_chirho.group(1))
            condition_chirho = re_chirho.match(r"\s*#\s*(?:if|ifdef|ifndef|elif)\b(.*)$", line_chirho)
            if condition_chirho:
                tested_chirho.update(
                    name_chirho
                    for name_chirho in re_chirho.findall(r"\b[A-Za-z_][A-Za-z0-9_]*\b", condition_chirho.group(1))
                    if name_chirho != "defined"
                )
    return names_chirho, tested_chirho


def command_line_names_chirho():
    """The names the command line of a run defines, for either package."""
    words_chirho = TARGET_MACROS_CHIRHO + [
        option_chirho for options_chirho in CPP_OPTIONS_CHIRHO.values() for option_chirho in options_chirho
    ]
    return {word_chirho[2:].split("=")[0] for word_chirho in words_chirho}


def macros_chirho(flags_chirho, text_chirho):
    """The macros defined at the end of a translation unit of this text, each name's
    definition as the compiler's `-dM` prints it; None when the compiler stops."""
    command_chirho = [
        flags_chirho["cc"],
        *flags_chirho["cflags"],
        *TARGET_MACROS_CHIRHO,
        *[f"-I{directory_chirho}" for directory_chirho in flags_chirho["includes"]],
        "-E",
        "-dM",
        "-x",
        "c",
        "-",
    ]
    result_chirho = run_chirho(command_chirho, stdin_chirho=text_chirho.encode())
    if result_chirho.returncode != 0:
        return None
    found_chirho = {}
    for line_chirho in result_chirho.stdout.decode(errors="replace").splitlines():
        definition_chirho = re_chirho.match(r"#define ([A-Za-z_][A-Za-z0-9_]*)(.*)$", line_chirho)
        if definition_chirho:
            found_chirho[definition_chirho.group(1)] = definition_chirho.group(2).strip()
    return found_chirho


def changes_chirho(names_chirho, before_chirho, after_chirho):
    """What a header changed of these names: each one's definition after it, or None for
    one it left undefined."""
    return {
        name_chirho: after_chirho.get(name_chirho)
        for name_chirho in names_chirho
        if before_chirho.get(name_chirho) != after_chirho.get(name_chirho)
    }


def measure_headers_chirho(flags_chirho, installed_rts_chirho):
    """The tested names to be measured, and each header that is not vendored: its kind
    and its changes to the tested names."""
    tested_chirho, headers_chirho = condition_names_chirho()
    configured_chirho, tested_by_configuration_chirho = configured_names_chirho()
    tested_chirho |= tested_by_configuration_chirho
    command_line_chirho = command_line_names_chirho()
    predefined_chirho = sorted((tested_chirho - command_line_chirho) & set(macros_chirho(flags_chirho, "")))
    if predefined_chirho:
        sys_chirho.exit(f"the C compiler defines {predefined_chirho} by itself, which typing mode does not model")
    lines_chirho = [
        f"measured {name_chirho}"
        for name_chirho in sorted(tested_chirho - configured_chirho - command_line_chirho)
        if not re_chirho.fullmatch(r"[a-z0-9_]+_HOST_(OS|ARCH)", name_chirho)
    ]
    on_names_chirho = lambda found_chirho: {
        name_chirho: found_chirho.get(name_chirho) for name_chirho in tested_chirho
    }
    vendored_chirho = flags_chirho["includes"][:-1]
    configuration_chirho = '#include "ghcconfig.h"\n'
    # `ghcconfig.h` is included by GHC's runtime headers, not by a `.hsc` file.
    for header_chirho in sorted(headers_chirho | {"ghcconfig.h"}):
        if any((directory_chirho / header_chirho).is_file() for directory_chirho in vendored_chirho):
            continue
        if (installed_rts_chirho / header_chirho).is_file():
            include_chirho = f'#include "{header_chirho}"\n'
            alone_chirho = macros_chirho(flags_chirho, include_chirho)
            configured_after_chirho = macros_chirho(flags_chirho, configuration_chirho + include_chirho)
            if header_chirho == "ghcconfig.h":
                # The configuration is the vendored configure headers, which its stand-in
                # includes.
                both_chirho = '#include "ghcautoconf.h"\n#include "ghcplatform.h"\n'
                configured_chirho = on_names_chirho(alone_chirho) == on_names_chirho(
                    macros_chirho(flags_chirho, both_chirho)
                )
                if not configured_chirho:
                    sys_chirho.exit("ghcconfig.h is not the two configure headers")
            else:
                configured_chirho = alone_chirho is not None and on_names_chirho(
                    alone_chirho
                ) == on_names_chirho(configured_after_chirho)
            kind_chirho = "runtime configured" if configured_chirho else "runtime"
            contexts_chirho = [configuration_chirho]
            if not configured_chirho and alone_chirho is not None:
                contexts_chirho.append("")
        else:
            include_chirho = f"#include <{header_chirho}>\n"
            probe_chirho = run_chirho(
                [flags_chirho["cc"], *flags_chirho["cflags"], "-E", "-x", "c", "-"],
                stdin_chirho=include_chirho.encode(),
            )
            if probe_chirho.returncode != 0:
                lines_chirho.append(f"header {header_chirho} absent")
                continue
            kind_chirho = "system"
            contexts_chirho = ["", configuration_chirho, '#include "HsBaseConfig.h"\n']
        seen_chirho = []
        for prefix_chirho in contexts_chirho:
            before_chirho = macros_chirho(flags_chirho, prefix_chirho)
            after_chirho = macros_chirho(flags_chirho, prefix_chirho + include_chirho)
            if before_chirho is None or after_chirho is None:
                sys_chirho.exit(f"measuring {header_chirho} after {prefix_chirho!r} failed")
            seen_chirho.append(changes_chirho(tested_chirho, before_chirho, after_chirho))
        if any(changed_chirho != seen_chirho[0] for changed_chirho in seen_chirho):
            sys_chirho.exit(f"what {header_chirho} changes depends on what is included before it")
        lines_chirho.append(f"header {header_chirho} {kind_chirho}")
        for name_chirho, value_chirho in sorted(seen_chirho[0].items()):
            if value_chirho is None:
                lines_chirho.append(f"undefine {header_chirho} {name_chirho}")
            else:
                lines_chirho.append(f"define {header_chirho} {name_chirho} {value_chirho}".rstrip())
    return lines_chirho


def main_chirho():
    parser_chirho = argparse_chirho.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser_chirho.add_argument("--hsc2hs", default="hsc2hs")
    parser_chirho.add_argument("--ghc", default="ghc")
    parser_chirho.add_argument("--ghc-pkg", default="ghc-pkg")
    parser_chirho.add_argument("--keep", type=pathlib_chirho.Path)
    parser_chirho.add_argument("--write", action="store_true")
    arguments_chirho = parser_chirho.parse_args()

    if output_of_chirho([arguments_chirho.hsc2hs, "--version"]) != "hsc2hs version 0.68.10":
        sys_chirho.exit("this measures the hsc2hs of GHC 9.14.1, version 0.68.10")
    libdir_chirho = pathlib_chirho.Path(output_of_chirho([arguments_chirho.ghc, "--print-libdir"]))
    template_chirho = libdir_chirho / "template-hsc.h"
    if hashlib_chirho.sha256(template_chirho.read_bytes()).hexdigest() != TEMPLATE_SHA256_CHIRHO:
        sys_chirho.exit(f"{template_chirho} is not GHC 9.14.1's template")
    installed_rts_chirho = next(
        pathlib_chirho.Path(directory_chirho)
        for directory_chirho in output_of_chirho(
            [arguments_chirho.ghc_pkg, "field", "rts", "include-dirs", "--simple-output"]
        ).split()
        if (pathlib_chirho.Path(directory_chirho) / "Rts.h").is_file()
    )
    info_chirho = output_of_chirho([arguments_chirho.ghc, "--info"])
    setting_chirho = lambda name_chirho: re_chirho.search(
        r'\("%s","([^"]*)"\)' % re_chirho.escape(name_chirho), info_chirho
    ).group(1)
    flags_chirho = {
        "cc": setting_chirho("C compiler command"),
        "cflags": setting_chirho("C compiler flags").split(),
        "lflags": setting_chirho("C compiler link flags").split(),
        "includes": include_directories_chirho(installed_rts_chirho),
    }
    sdk_chirho = output_of_chirho(["xcrun", "--show-sdk-version"])

    cc_chirho = output_of_chirho([flags_chirho["cc"], "--version"]).splitlines()[0]
    lines_chirho = [f"cc {cc_chirho}", f"sdk {sdk_chirho}"]
    for package_chirho in sorted(CPP_OPTIONS_CHIRHO):
        lines_chirho.append(" ".join(["options", package_chirho, *CPP_OPTIONS_CHIRHO[package_chirho]]))
    lines_chirho.extend(measure_headers_chirho(flags_chirho, installed_rts_chirho))

    differing_chirho = 0
    with tempfile_chirho.TemporaryDirectory(prefix="hsc2hs-chirho-") as scratch_chirho:
        scratch_chirho = pathlib_chirho.Path(scratch_chirho)
        marked_template_chirho = scratch_chirho / "template-marked-chirho.h"
        marked_template_chirho.write_bytes(template_chirho.read_bytes() + MARKED_MACROS_CHIRHO.encode())
        for label_chirho, package_chirho, cwd_chirho, path_chirho in runs_chirho():
            flat_chirho = label_chirho.replace("/", "-")[: -len(".hsc")]
            ghc_chirho, error_chirho = hsc2hs_chirho(
                arguments_chirho, flags_chirho, template_chirho, package_chirho, cwd_chirho, path_chirho,
                scratch_chirho / f"{flat_chirho}-ghc.hs",
            )
            if ghc_chirho is None:
                lines_chirho.append(f"refused {label_chirho} {stopped_at_chirho(error_chirho)}")
                continue
            marked_chirho, error_chirho = hsc2hs_chirho(
                arguments_chirho, flags_chirho, marked_template_chirho, package_chirho, cwd_chirho, path_chirho,
                scratch_chirho / f"{flat_chirho}-marked.hs",
            )
            if marked_chirho is None:
                print(f"different {label_chirho}: the marked run failed:\n{error_chirho}")
                differing_chirho += 1
                continue
            values_chirho = [
                (found_chirho.group(1).decode(), int(found_chirho.group(2)))
                for found_chirho in MARK_CHIRHO.finditer(marked_chirho)
            ]
            typing_chirho = MARK_CHIRHO.sub(lambda found_chirho: PLACEHOLDERS_CHIRHO[found_chirho.group(1).decode()], marked_chirho)
            derived_chirho = MARK_CHIRHO.sub(
                lambda found_chirho: ghc_form_chirho(found_chirho.group(1).decode(), int(found_chirho.group(2))),
                marked_chirho,
            )
            if arguments_chirho.keep:
                arguments_chirho.keep.mkdir(parents=True, exist_ok=True)
                (arguments_chirho.keep / f"{flat_chirho}.ghc.hs").write_bytes(ghc_chirho)
                (arguments_chirho.keep / f"{flat_chirho}.typing.hs").write_bytes(typing_chirho)
            if derived_chirho != ghc_chirho or b"\x1e" in typing_chirho or b"\x1f" in typing_chirho:
                print(f"different {label_chirho}: the marked output does not give GHC's")
                differing_chirho += 1
                continue
            lines_chirho.append(
                f"written {label_chirho} {hashlib_chirho.sha256(typing_chirho).hexdigest()} "
                f"{hashlib_chirho.sha256(ghc_chirho).hexdigest()} {len(values_chirho)}"
            )
            lines_chirho.extend(f"value {kind_chirho} {number_chirho}" for kind_chirho, number_chirho in values_chirho)

    text_chirho = "\n".join(lines_chirho) + "\n"
    if differing_chirho:
        sys_chirho.exit(f"{differing_chirho} files differ; nothing written")
    if arguments_chirho.write:
        KEPT_CHIRHO.write_text(text_chirho)
        print(f"wrote {KEPT_CHIRHO.name}: {sum(line.startswith('written') for line in lines_chirho)} written, "
              f"{sum(line.startswith('refused') for line in lines_chirho)} refused")
        return
    if not KEPT_CHIRHO.is_file() or KEPT_CHIRHO.read_text() != text_chirho:
        sys_chirho.exit(f"{KEPT_CHIRHO.name} is not what hsc2hs gives now; rerun with --write")
    print(f"{KEPT_CHIRHO.name} agrees")


if __name__ == "__main__":
    main_chirho()
