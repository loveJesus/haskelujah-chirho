// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Inputs that must end with an error, and the file and line the error names.
//!
//! The tests pin that an input is refused and where, not the wording of the message.
//! `REFUSED_BY_CLANG_CHIRHO` holds inputs Apple clang 21.0.0 refuses too, with the line
//! clang reports. `REFUSED_HERE_ONLY_CHIRHO` holds inputs clang accepts and this crate
//! refuses on purpose, because it does not do what they ask for.
//! workflow: next-pipeline-chirho/preprocessor-chirho

use crate::{
    CLANG_PREDEFINES_CHIRHO, ConfigChirho, CppErrorChirho, IncludedFileChirho, preprocess_chirho,
};

const MAIN_NAME_CHIRHO: &str = "main.hs";

/// Runs `text_chirho` as the main file with the headers of `headers_chirho` (name, text)
/// findable under exactly their names.
fn run_with_chirho(
    text_chirho: &str,
    headers_chirho: &[(&str, &str)],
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
        defines_chirho: CLANG_PREDEFINES_CHIRHO,
        forced_includes_chirho: &[],
        resolver_chirho: &resolver_chirho,
    };
    preprocess_chirho(MAIN_NAME_CHIRHO, text_chirho, &config_chirho)
}

/// Every input must be refused with an error at its line of the main file.
fn assert_refused_chirho(cases_chirho: &[(&str, u32)]) {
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
                {
                    failures_chirho.push(format!(
                        "{text_chirho:?} must fail at line {line_chirho}, and failed with {error_chirho}"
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
    ("__has_include\n", 1),
    // #include.
    ("#include\n", 1),
    ("#include x\n", 1),
    ("#include MACRO\n", 1),
    ("#include \"missing.h\"\n", 1),
    ("#include \"\"\n", 1),
    ("#include <>\n", 1),
    ("#include \"missing.h\n", 1),
    ("#include <missing.h\n", 1),
    ("#include_next <x.h>\n", 1),
    ("#import \"x.h\"\n", 1),
    ("#embed \"x\"\n", 1),
    ("#__include_macros \"x\"\n", 1),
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
    // An include named by a macro.
    ("#define H \"x.h\"\n#include H\n", 2),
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
    assert_refused_chirho(REFUSED_BY_CLANG_CHIRHO);
}

#[test]
fn unsupported_inputs_are_refused_chirho() {
    assert_refused_chirho(REFUSED_HERE_ONLY_CHIRHO);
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
    assert_eq!(
        (
            own_includer_chirho.file_chirho.as_str(),
            own_includer_chirho.line_chirho
        ),
        ("self.h", 1)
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
    for text_chirho in [parentheses_chirho, negations_chirho, calls_chirho] {
        let outcome_chirho = run_with_chirho(&text_chirho, &[]);
        assert!(
            outcome_chirho.is_err(),
            "nesting {DEPTH_CHIRHO} deep was accepted"
        );
    }
}

/// The definitions and the forced includes of one command line.
type CommandLineChirho<'a> = (&'a [(&'a str, &'a str)], &'a [&'a str]);

/// A command line that could not be written as one `#define` or `#include` line each is
/// refused before anything is read.
#[test]
fn bad_command_lines_are_refused_chirho() {
    let resolver_chirho = |_: &str, _: bool, _: &str| -> Option<IncludedFileChirho> { None };
    let cases_chirho: [CommandLineChirho<'_>; 7] = [
        (&[("", "1")], &[]),
        (&[("1A", "1")], &[]),
        (&[("A B", "1")], &[]),
        (&[("F(x)", "x")], &[]),
        (&[("A", "1\n#define B 2")], &[]),
        (&[], &[""]),
        (&[], &["a\"\n#define B 2\n#include \"b"]),
    ];
    for (defines_chirho, forced_includes_chirho) in cases_chirho {
        let config_chirho = ConfigChirho {
            defines_chirho,
            forced_includes_chirho,
            resolver_chirho: &resolver_chirho,
        };
        let error_chirho = preprocess_chirho(MAIN_NAME_CHIRHO, "x\n", &config_chirho)
            .expect_err("a bad command line is refused");
        assert_eq!(
            (error_chirho.file_chirho.as_str(), error_chirho.line_chirho),
            ("<command line>", 0),
            "{defines_chirho:?} {forced_includes_chirho:?}"
        );
    }
}

/// A forced include that cannot be found is an error of the command line's own buffer,
/// and so is an error inside a definition given there.
#[test]
fn command_line_faults_name_the_predefines_chirho() {
    let resolver_chirho = |_: &str, _: bool, _: &str| -> Option<IncludedFileChirho> { None };
    let missing_chirho = preprocess_chirho(
        MAIN_NAME_CHIRHO,
        "x\n",
        &ConfigChirho {
            defines_chirho: &[],
            forced_includes_chirho: &["missing.h"],
            resolver_chirho: &resolver_chirho,
        },
    )
    .expect_err("a missing forced include is refused");
    assert_eq!(missing_chirho.file_chirho, crate::PREDEFINES_NAME_CHIRHO);
}
