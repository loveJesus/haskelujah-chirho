// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Inputs that must end with an error, and the file, line and kind the error has.
//!
//! The tests pin that an input is refused, where, and as what kind of failure, not the
//! wording of the message. `REFUSED_BY_CLANG_CHIRHO` holds inputs Apple clang 21.0.0
//! refuses too, with the line clang reports: a wrong source. `REFUSED_HERE_ONLY_CHIRHO`
//! holds what this crate refuses on purpose because it does not do what is asked for, and
//! clang takes it: a gap, which must never be reported as a wrong source.
//! workflow: next-pipeline-chirho/sources-chirho/preprocessor-chirho

use crate::printer_chirho::BoundedTextChirho;
use crate::{
    COMMAND_LINE_NAME_CHIRHO, ConfigChirho, CppErrorChirho, CppErrorKindChirho, IncludedFileChirho,
    LimitsChirho, MacroOptionChirho, PREDEFINES_NAME_CHIRHO, preprocess_chirho,
};

const MAIN_NAME_CHIRHO: &str = "main.hs";

/// Runs `text_chirho` as the main file with the headers of `headers_chirho` (name, text)
/// findable under exactly their names.
fn run_with_chirho(
    text_chirho: &str,
    headers_chirho: &[(&str, &str)],
) -> Result<String, CppErrorChirho> {
    run_limited_chirho(text_chirho, headers_chirho, LimitsChirho::DEFAULT_CHIRHO)
}

fn run_limited_chirho(
    text_chirho: &str,
    headers_chirho: &[(&str, &str)],
    limits_chirho: LimitsChirho,
) -> Result<String, CppErrorChirho> {
    let resolver_chirho = |name_chirho: &str, _: bool, _: &str| -> Option<IncludedFileChirho> {
        headers_chirho
            .iter()
            .find(|(header_chirho, _)| *header_chirho == name_chirho)
            .map(|(header_chirho, header_text_chirho)| IncludedFileChirho {
                name_chirho: (*header_chirho).to_owned(),
                identity_chirho: (*header_chirho).to_owned(),
                text_chirho: (*header_text_chirho).to_owned(),
            })
    };
    let config_chirho = ConfigChirho {
        macro_options_chirho: &[],
        forced_includes_chirho: &[],
        resolver_chirho: &resolver_chirho,
        limits_chirho,
    };
    preprocess_chirho(MAIN_NAME_CHIRHO, text_chirho, &config_chirho)
}

/// Every input must be refused with an error of this kind at its line of the main file.
fn assert_refused_chirho(cases_chirho: &[(&str, u32)], kind_chirho: CppErrorKindChirho) {
    let mut failures_chirho = Vec::new();
    for (text_chirho, line_chirho) in cases_chirho {
        match run_with_chirho(text_chirho, &[]) {
            Ok(output_chirho) => {
                failures_chirho.push(format!(
                    "{text_chirho:?} was accepted and gave {output_chirho:?}"
                ));
            }
            Err(error_chirho) => {
                if error_chirho.file_chirho != MAIN_NAME_CHIRHO
                    || error_chirho.line_chirho != *line_chirho
                    || error_chirho.kind_chirho != kind_chirho
                {
                    failures_chirho.push(format!(
                        "{text_chirho:?} must fail at line {line_chirho} as {kind_chirho:?}, and failed as {:?} with {error_chirho}",
                        error_chirho.kind_chirho
                    ));
                }
            }
        }
    }
    assert!(
        failures_chirho.is_empty(),
        "{} of {} inputs:\n{}",
        failures_chirho.len(),
        cases_chirho.len(),
        failures_chirho.join("\n")
    );
}

const REFUSED_BY_CLANG_CHIRHO: &[(&str, u32)] = &[
    // #error, and conditionals that do not pair up.
    ("#error stop\n", 1),
    ("a\n#if 1\nb\n", 2),
    ("#else\n", 1),
    ("#endif\n", 1),
    ("#elif 1\n", 1),
    ("#else\n#endif\n", 1),
    ("#if 1\n#endif\n#endif\n", 3),
    ("#if 1\n#else\n#else\n#endif\n", 3),
    ("#if 1\n#else\n#elif 1\n#endif\n", 3),
    ("#if 0\n#else\n#else\n#endif\n", 3),
    ("#if 0\n#else\n#elif 1\n#endif\n", 3),
    ("#if 0\n#else\n#else\n", 3),
    ("#if 1\n#else\n#elifdef A\n#endif\n", 3),
    ("#if 0\n#else\n#elifndef A\n#endif\n", 3),
    // Conditions.
    ("#if\n#endif\n", 1),
    ("#if 1 +\n#endif\n", 1),
    ("#if (1\n#endif\n", 1),
    ("#if 1 1\n#endif\n", 1),
    ("#if 1/0\n#endif\n", 1),
    ("#if 1%0\n#endif\n", 1),
    ("#if 1 ? 2\n#endif\n", 1),
    ("#if 1 : 2\n#endif\n", 1),
    ("#if 1 ? 2 : \n#endif\n", 1),
    ("#if (1 ? 2)\n#endif\n", 1),
    ("#if 1 +* 2\n#endif\n", 1),
    ("#if ()\n#endif\n", 1),
    ("#if 1 (\n#endif\n", 1),
    ("#if 1,2\n#endif\n", 1),
    ("#if 1 ? 1 : 2 , 0\n#endif\n", 1),
    ("#if 0 , 1 ? 1 : 0\n#endif\n", 1),
    ("#if )\n#endif\n", 1),
    ("#if 1 )\n#endif\n", 1),
    ("#if \"s\"\n#endif\n", 1),
    ("#if 1 = 1\n#endif\n", 1),
    ("#if 1 //comment\nyes\n#endif\n", 1),
    ("#if 1 'unterminated\n#endif\n", 1),
    ("#if 0\n#elif\n#endif\n", 2),
    // Numbers in conditions. A literal too large for 64 bits is refused even where its
    // value is not used.
    ("#if 1.0\n#endif\n", 1),
    ("#if 089\n#endif\n", 1),
    ("#if 1x\n#endif\n", 1),
    ("#if 1z\n#endif\n", 1),
    ("#if 1i\n#endif\n", 1),
    ("#if 0x\n#endif\n", 1),
    ("#if 0b\n#endif\n", 1),
    ("#if 1lL\n#endif\n", 1),
    ("#if 1uu\n#endif\n", 1),
    ("#if 1lul\n#endif\n", 1),
    ("#if 99999999999999999999\n#endif\n", 1),
    ("#if 0x7fffffffffffffffffff\n#endif\n", 1),
    ("#if 0 && 99999999999999999999\n#endif\n", 1),
    ("#if 1 || 99999999999999999999\n#endif\n", 1),
    ("#if 0 && 089\n#endif\n", 1),
    ("#if 0 && 1.0\n#endif\n", 1),
    // `defined`, #ifdef and their relatives.
    ("#if defined\n#endif\n", 1),
    ("#if defined(\n#endif\n", 1),
    ("#if defined(A\n#endif\n", 1),
    ("#if defined 1\n#endif\n", 1),
    ("#ifdef\n#endif\n", 1),
    ("#ifdef 1\n#endif\n", 1),
    ("#ifndef\n#endif\n", 1),
    ("#if 0\n#elifdef\n#endif\n", 2),
    ("#if 0\n#elifdef 1\n#endif\n", 2),
    // #define and #undef.
    ("#define\n", 1),
    ("#define 1\n", 1),
    ("#define defined\n", 1),
    ("#define defined 1\n", 1),
    ("#define ## x\n", 1),
    ("#define A ##\n", 1),
    ("#define A ## b\n", 1),
    ("#define A b ##\n", 1),
    ("#define F(\n", 1),
    ("#define F(a\n", 1),
    ("#define F(a,a) a\n", 1),
    ("#define F(a b) a\n", 1),
    ("#define F(1) a\n", 1),
    ("#define F(a,) a\n", 1),
    ("#undef\n", 1),
    ("#undef 1\n", 1),
    ("#undef defined\n", 1),
    // Macro calls.
    ("#define F(x) x\nF(1,2)\n", 2),
    ("#define F(x,y) x\nF(1)\n", 2),
    ("#define F() x\nF(1)\n", 2),
    ("#define F() x\nF( )\n", 2),
    ("#define F(x,y) x\nF()\n", 2),
    ("#define F(x,y,z) x\nF(1,2)\n", 2),
    ("#define F(x) x\na\nF(1\n", 3),
    ("#define F(x) x\n#if F(\n#endif\n", 2),
    ("#define F(x) x\nF(\n#unknown\n)\n", 2),
    ("#define F(x) x\nF(\n#include \"x.h\"\n)\n", 3),
    ("#define F(x) x\nF(\n#pragma once\n)\n", 3),
    ("#define F(x) x\nF(a\n#error inside args\n)\n", 3),
    // #include.
    ("#include\n", 1),
    ("#include x\n", 1),
    ("#include MACRO\n", 1),
    ("#include \"missing.h\"\n", 1),
    ("#include \"\"\n", 1),
    ("#include <>\n", 1),
    ("#include \"missing.h\n", 1),
    ("#include <missing.h\n", 1),
    ("#define OPEN <x.h\n#include OPEN\n", 2),
    // #line.
    ("#line\n", 1),
    ("#line x\n", 1),
    ("#line 5 x\n", 1),
    ("#line 12a\n", 1),
    ("#line 99999999999\n", 1),
    ("#line 5 L\"x\"\n", 1),
    ("#line -1\n", 1),
    ("#line 0x10\n", 1),
    // Text.
    ("a /* never closed\nb\n", 1),
    ("<<<<<<< HEAD\nx\n=======\ny\n>>>>>>> other\n", 1),
];

const REFUSED_HERE_ONLY_CHIRHO: &[(&str, u32)] = &[
    // Token pasting and variadic macros.
    ("#define P a ## b\nP\n", 1),
    ("#define V(...) x\n", 1),
    ("#define V(a...) x\n", 1),
    // Every pragma but `once`, and the directives that only leave a mark in object files.
    ("x\n#pragma GCC poison x\n", 2),
    ("#pragma\n", 1),
    ("#pragma mark hello\n", 1),
    ("#ident \"x\"\n", 1),
    ("#sccs \"x\"\n", 1),
    // An include named by a macro, quoted or in angle brackets.
    ("#define H \"x.h\"\n#include H\n", 2),
    ("#define H <x.h>\n#include H\n", 2),
    // Directives and a builtin that are not done at all. With these very inputs clang
    // fails too, for a file that is missing or a name out of place.
    ("#include_next <x.h>\n", 1),
    ("#import \"x.h\"\n", 1),
    ("#embed \"x\"\n", 1),
    ("#__include_macros \"x\"\n", 1),
    ("__has_include\n", 1),
    // An escape in the file name of #line.
    ("#line 5 \"a\\\\b\"\n", 1),
    // Builtin macros whose value depends on the clock, the target or the compiler.
    ("x\n__DATE__\n", 2),
    ("__TIME__\n", 1),
    ("__TIMESTAMP__\n", 1),
    ("__BASE_FILE__\n", 1),
    ("__FILE_NAME__\n", 1),
    ("__has_feature(x)\n", 1),
    ("#if __has_include(\"x.h\")\n#endif\n", 1),
    ("#if __has_attribute(x)\n#endif\n", 1),
    // Character constants and the `wb` suffix in conditions.
    ("#if 'a' == 97\n#endif\n", 1),
    ("#if 1wb\n#endif\n", 1),
    // A universal character name inside an identifier, which clang turns into the
    // character it names.
    ("x\ny a\\u00e9\n", 2),
    ("c\\U000000e9\n", 1),
    // A NUL character.
    ("a\0b\n", 1),
    ("x\n\0\n", 2),
];

#[test]
fn inputs_clang_refuses_are_refused_chirho() {
    assert_refused_chirho(REFUSED_BY_CLANG_CHIRHO, CppErrorKindChirho::SourceChirho);
}

#[test]
fn unsupported_inputs_are_refused_chirho() {
    assert_refused_chirho(
        REFUSED_HERE_ONLY_CHIRHO,
        CppErrorKindChirho::UnsupportedChirho,
    );
}

/// The file and line of an error follow `#line`, as clang's messages do.
#[test]
fn errors_follow_line_directives_chirho() {
    let renamed_chirho = run_with_chirho("#line 100 \"renamed.hs\"\n#error x\n", &[])
        .expect_err("#error is refused");
    assert_eq!(
        (
            renamed_chirho.file_chirho.as_str(),
            renamed_chirho.line_chirho
        ),
        ("renamed.hs", 100)
    );
    let renumbered_chirho =
        run_with_chirho("#line 100\n\n#error x\n", &[]).expect_err("#error is refused");
    assert_eq!(
        (
            renumbered_chirho.file_chirho.as_str(),
            renumbered_chirho.line_chirho
        ),
        (MAIN_NAME_CHIRHO, 101)
    );
}

/// An error inside an included file names that file, and a conditional left open at the
/// end of a header is an error there, not something the including file may close.
#[test]
fn errors_in_headers_name_the_header_chirho() {
    let headers_chirho = [
        ("bad.h", "ok\n\n#error inside header\n"),
        ("open.h", "#if 1\nopen\n"),
    ];
    let bad_chirho =
        run_with_chirho("a\n#include \"bad.h\"\n", &headers_chirho).expect_err("#error is refused");
    assert_eq!(
        (bad_chirho.file_chirho.as_str(), bad_chirho.line_chirho),
        ("bad.h", 3)
    );
    let open_chirho = run_with_chirho("a\n#include \"open.h\"\nb\n#endif\n", &headers_chirho)
        .expect_err("an open conditional is refused");
    assert_eq!(
        (open_chirho.file_chirho.as_str(), open_chirho.line_chirho),
        ("open.h", 1)
    );
}

/// Growth is bounded: a file that includes itself, and nesting deeper than any real
/// source has, end with an error instead of exhausting the stack or the memory.
#[test]
fn runaway_inputs_are_refused_chirho() {
    let own_includer_chirho = run_with_chirho(
        "#include \"self.h\"\n",
        &[("self.h", "#include \"self.h\"\n")],
    )
    .expect_err("endless inclusion is refused");
    // clang has the same bound on nested includes and reports the same error.
    assert_eq!(
        (
            own_includer_chirho.file_chirho.as_str(),
            own_includer_chirho.line_chirho,
            own_includer_chirho.kind_chirho
        ),
        ("self.h", 1, CppErrorKindChirho::SourceChirho)
    );

    // Far deeper than the limits, and small enough that the work to reach them is short:
    // every level of a nested call reads the rest of the text again.
    const DEPTH_CHIRHO: usize = 2_000;
    let parentheses_chirho = format!(
        "#if {}1{}\n#endif\n",
        "(".repeat(DEPTH_CHIRHO),
        ")".repeat(DEPTH_CHIRHO)
    );
    let negations_chirho = format!("#if {}1\n#endif\n", "!".repeat(DEPTH_CHIRHO));
    let calls_chirho = format!(
        "#define A(x) x\n{}1{}\n",
        "A(".repeat(DEPTH_CHIRHO),
        ")".repeat(DEPTH_CHIRHO)
    );
    // clang goes deeper than this crate does, so these are bounds, not wrong sources.
    for text_chirho in [parentheses_chirho, negations_chirho, calls_chirho] {
        let error_chirho =
            run_with_chirho(&text_chirho, &[]).expect_err("nesting far past the bound is refused");
        assert_eq!(error_chirho.kind_chirho, CppErrorKindChirho::LimitChirho);
    }
}

/// The three budgets of a run each end it with a limit error, and a source that stays
/// inside them is not disturbed.
#[test]
fn budgets_end_a_run_chirho() {
    let roomy_chirho = LimitsChirho::DEFAULT_CHIRHO;
    // Forty macros that each name the next one twice: two to the fortieth tokens.
    let mut doubling_chirho = String::new();
    for level_chirho in 0..40 {
        doubling_chirho.push_str(&format!(
            "#define D{level_chirho} D{} D{}\n",
            level_chirho + 1,
            level_chirho + 1
        ));
    }
    doubling_chirho.push_str("D0\n");
    let work_chirho = run_limited_chirho(
        &doubling_chirho,
        &[],
        LimitsChirho {
            max_work_chirho: 100_000,
            ..roomy_chirho
        },
    )
    .expect_err("an expansion without end in sight is refused");
    assert_eq!(work_chirho.kind_chirho, CppErrorKindChirho::LimitChirho);

    // The same growth through arguments, where a whole argument is copied at once.
    let mut copying_chirho = String::from("#define C0(x) x x x x x x x x\n");
    for level_chirho in 1..12 {
        copying_chirho.push_str(&format!(
            "#define C{level_chirho}(x) C{}(x x x x x x x x)\n",
            level_chirho - 1
        ));
    }
    copying_chirho.push_str("C11(a)\n");
    let copied_chirho = run_limited_chirho(
        &copying_chirho,
        &[],
        LimitsChirho {
            max_work_chirho: 100_000,
            ..roomy_chirho
        },
    )
    .expect_err("copied arguments count as work");
    assert_eq!(copied_chirho.kind_chirho, CppErrorKindChirho::LimitChirho);

    let long_chirho = "a line of plain text that is simply printed again\n".repeat(100);
    let output_chirho = run_limited_chirho(
        &long_chirho,
        &[],
        LimitsChirho {
            max_output_bytes_chirho: 1_000,
            ..roomy_chirho
        },
    )
    .expect_err("output past the bound is refused");
    assert_eq!(output_chirho.kind_chirho, CppErrorKindChirho::LimitChirho);

    // One reading of the header fits and eight do not: a file counts each time it is read.
    let header_chirho = "h\n".repeat(100);
    let small_files_chirho = LimitsChirho {
        max_file_bytes_chirho: 1_000,
        ..roomy_chirho
    };
    let included_chirho = run_limited_chirho(
        &"#include \"big.h\"\n".repeat(8),
        &[("big.h", &header_chirho)],
        small_files_chirho,
    )
    .expect_err("a header read again and again is refused");
    assert_eq!(
        (
            included_chirho.file_chirho.as_str(),
            included_chirho.kind_chirho
        ),
        (MAIN_NAME_CHIRHO, CppErrorKindChirho::LimitChirho)
    );
    assert!(included_chirho.line_chirho >= 2, "{included_chirho}");
    let main_chirho = run_limited_chirho(&"m\n".repeat(600), &[], small_files_chirho)
        .expect_err("a main file past the bound is refused");
    assert_eq!(main_chirho.kind_chirho, CppErrorKindChirho::LimitChirho);

    // Inside the same bounds an ordinary source goes through.
    let fine_chirho = run_limited_chirho(
        "#include \"big.h\"\n#define TWICE(x) x x\nTWICE(ok)\n",
        &[("big.h", "h\n")],
        LimitsChirho {
            max_work_chirho: 100_000,
            max_file_bytes_chirho: 1_000,
            max_output_bytes_chirho: 1_000,
        },
    )
    .expect("a small source stays inside small bounds");
    assert!(fine_chirho.contains("\nok ok\n"), "{fine_chirho:?}");
}

/// The text a run writes never holds more than its bound: a write that would pass it is
/// left out whole, and so is every write after it, however small. Every byte the printer
/// writes goes through this text.
#[test]
fn the_output_never_holds_more_than_its_bound_chirho() {
    let mut text_chirho = BoundedTextChirho::new_chirho(5);
    text_chirho.push_str_chirho("abc");
    text_chirho.push_chirho('d');
    text_chirho.push_str_chirho("");
    assert_eq!(
        (text_chirho.text_chirho(), text_chirho.is_over_chirho()),
        ("abcd", false)
    );
    text_chirho.push_str_chirho("ef");
    assert_eq!(
        (text_chirho.text_chirho(), text_chirho.is_over_chirho()),
        ("abcd", true)
    );
    // What is held stays the start of the output: nothing follows text that was left out.
    text_chirho.push_chirho('g');
    assert_eq!(text_chirho.text_chirho(), "abcd");

    // A character of several bytes fits whole, to the last byte of the bound, or not at
    // all.
    let mut exact_chirho = BoundedTextChirho::new_chirho(5);
    exact_chirho.push_str_chirho("abc");
    exact_chirho.push_chirho('\u{e9}');
    assert_eq!(
        (exact_chirho.text_chirho(), exact_chirho.is_over_chirho()),
        ("abc\u{e9}", false)
    );
    let mut wide_chirho = BoundedTextChirho::new_chirho(5);
    wide_chirho.push_str_chirho("abcd");
    wide_chirho.push_chirho('\u{e9}');
    assert_eq!(
        (wide_chirho.text_chirho(), wide_chirho.is_over_chirho()),
        ("abcd", true)
    );

    let mut none_chirho = BoundedTextChirho::new_chirho(0);
    none_chirho.push_str_chirho("");
    assert!(!none_chirho.is_over_chirho());
    none_chirho.push_chirho('x');
    assert_eq!(
        (none_chirho.text_chirho(), none_chirho.is_over_chirho()),
        ("", true)
    );

    let mut unbounded_chirho = BoundedTextChirho::new_chirho(u64::MAX);
    unbounded_chirho.push_str_chirho("abc");
    assert_eq!(
        (
            unbounded_chirho.text_chirho(),
            unbounded_chirho.is_over_chirho()
        ),
        ("abc", false)
    );
}

/// The bound on output holds for everything a run writes: the markers of a main file
/// with no text and the final line end count like any other byte, so a run fits exactly
/// when its whole output does.
#[test]
fn the_output_bound_counts_every_byte_chirho() {
    let roomy_chirho = LimitsChirho::DEFAULT_CHIRHO;
    let headers_chirho = [("inner.h", "inner\n"), ("empty.h", "")];
    for source_chirho in [
        "",
        "one line\n",
        "no line end",
        "#define TWICE(x) x x\nTWICE(a)\n#include \"inner.h\"\nlast\n",
        // Nothing but markers: no token stands between these files.
        "#include \"empty.h\"\n#include \"empty.h\"\n#include \"empty.h\"\n",
    ] {
        let whole_chirho = run_limited_chirho(source_chirho, &headers_chirho, roomy_chirho)
            .unwrap_or_else(|error_chirho| panic!("{source_chirho:?}: {error_chirho}"));
        let bounded_chirho = |bytes_chirho: usize| {
            run_limited_chirho(
                source_chirho,
                &headers_chirho,
                LimitsChirho {
                    max_output_bytes_chirho: bytes_chirho as u64,
                    ..roomy_chirho
                },
            )
        };
        assert_eq!(
            bounded_chirho(whole_chirho.len()).as_deref(),
            Ok(whole_chirho.as_str()),
            "{source_chirho:?}"
        );
        for short_chirho in [whole_chirho.len() - 1, 0] {
            let error_chirho = bounded_chirho(short_chirho)
                .expect_err("an output longer than the bound is refused");
            assert_eq!(
                error_chirho.kind_chirho,
                CppErrorKindChirho::LimitChirho,
                "{source_chirho:?} within {short_chirho} bytes: {error_chirho}"
            );
        }
    }
}

/// The `-D` and `-U` words and the forced includes of one command line.
type CommandLineChirho<'a> = (&'a [MacroOptionChirho<'a>], &'a [&'a str]);

fn run_command_line_chirho(
    (macro_options_chirho, forced_includes_chirho): CommandLineChirho<'_>,
) -> Result<String, CppErrorChirho> {
    let resolver_chirho = |name_chirho: &str, _: bool, _: &str| -> Option<IncludedFileChirho> {
        (name_chirho == "there.h").then(|| IncludedFileChirho {
            name_chirho: name_chirho.to_owned(),
            identity_chirho: name_chirho.to_owned(),
            text_chirho: "there\n".to_owned(),
        })
    };
    let config_chirho = ConfigChirho {
        macro_options_chirho,
        forced_includes_chirho,
        resolver_chirho: &resolver_chirho,
        limits_chirho: LimitsChirho::DEFAULT_CHIRHO,
    };
    preprocess_chirho(MAIN_NAME_CHIRHO, "x\n", &config_chirho)
}

/// A word that cannot be written as one line of the text clang would read is refused
/// before anything is read, as a gap of this crate.
#[test]
fn unwritable_command_lines_are_refused_chirho() {
    use MacroOptionChirho::{DefineChirho, UndefineChirho};
    let cases_chirho: [CommandLineChirho<'_>; 5] = [
        (&[DefineChirho("A=1\n#define B 2")], &[]),
        (&[DefineChirho("A\rB")], &[]),
        (&[UndefineChirho("A\n#define B 2")], &[]),
        (&[], &["a\"\n#define B 2\n#include \"b"]),
        (&[], &["back\\slash.h"]),
    ];
    for case_chirho in cases_chirho {
        let error_chirho =
            run_command_line_chirho(case_chirho).expect_err("the command line is refused");
        assert_eq!(
            (
                error_chirho.file_chirho.as_str(),
                error_chirho.line_chirho,
                error_chirho.kind_chirho
            ),
            (
                COMMAND_LINE_NAME_CHIRHO,
                0,
                CppErrorKindChirho::UnsupportedChirho
            ),
            "{case_chirho:?}"
        );
    }
}

/// An error in a `-D` word or a forced include is reported where clang reports it: at the
/// word's line of `<command line>`, or at the forced include's line of `<built-in>`.
#[test]
fn command_line_faults_are_placed_as_clang_places_them_chirho() {
    use MacroOptionChirho::{DefineChirho, UndefineChirho};
    let cases_chirho: [(CommandLineChirho<'_>, &str, u32); 8] = [
        ((&[DefineChirho("F(x=2")], &[]), COMMAND_LINE_NAME_CHIRHO, 1),
        (
            (&[DefineChirho("A=1"), DefineChirho("F(x=2")], &[]),
            COMMAND_LINE_NAME_CHIRHO,
            2,
        ),
        // A body that ends in a backslash takes two lines of that file.
        (
            (&[DefineChirho("X=a\\"), DefineChirho("F(x=2")], &[]),
            COMMAND_LINE_NAME_CHIRHO,
            3,
        ),
        ((&[DefineChirho("=1")], &[]), COMMAND_LINE_NAME_CHIRHO, 1),
        ((&[DefineChirho("1A")], &[]), COMMAND_LINE_NAME_CHIRHO, 1),
        (
            (&[DefineChirho("A"), UndefineChirho("1")], &[]),
            COMMAND_LINE_NAME_CHIRHO,
            2,
        ),
        ((&[], &["missing.h"]), PREDEFINES_NAME_CHIRHO, 1),
        ((&[], &["there.h", ""]), PREDEFINES_NAME_CHIRHO, 2),
    ];
    for (case_chirho, file_chirho, line_chirho) in cases_chirho {
        let error_chirho =
            run_command_line_chirho(case_chirho).expect_err("the command line is refused");
        assert_eq!(
            (
                error_chirho.file_chirho.as_str(),
                error_chirho.line_chirho,
                error_chirho.kind_chirho
            ),
            (file_chirho, line_chirho, CppErrorKindChirho::SourceChirho),
            "{case_chirho:?}"
        );
    }
}
