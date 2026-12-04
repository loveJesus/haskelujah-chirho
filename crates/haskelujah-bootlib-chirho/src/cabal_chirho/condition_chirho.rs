// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! The conditions of `if` and `elif` in a cabal file: `flag(name)`, `os(name)`,
//! `arch(name)`, `true` and `false`, joined by `!`, `&&`, `||` and parentheses.
//!
//! Operating systems and architectures are told apart by the names and aliases Cabal
//! itself knows (`Distribution.System`). A name outside those tables is an error here,
//! where Cabal would quietly call it some other system: a misspelt name must not pick a
//! branch.
//! workflow: next-pipeline-chirho/sources-chirho/boot-libraries-chirho

use super::CabalErrorChirho;

/// Cabal's operating systems, each with the other names it answers to.
const SYSTEMS_CHIRHO: &[(&str, &[&str])] = &[
    ("linux", &[]),
    ("windows", &["mingw32", "win32", "cygwin32"]),
    ("osx", &["darwin"]),
    ("freebsd", &["kfreebsdgnu"]),
    ("openbsd", &[]),
    ("netbsd", &[]),
    ("dragonfly", &[]),
    ("solaris", &["solaris2"]),
    ("aix", &[]),
    ("hpux", &[]),
    ("irix", &[]),
    ("halvm", &[]),
    ("hurd", &["gnu"]),
    ("ios", &[]),
    (
        "android",
        &["linux-android", "linux-androideabi", "linux-androideabihf"],
    ),
    ("ghcjs", &[]),
    ("wasi", &[]),
    ("haiku", &[]),
];

/// Cabal's architectures, each with the other names it answers to.
const ARCHITECTURES_CHIRHO: &[(&str, &[&str])] = &[
    ("i386", &[]),
    ("x86_64", &[]),
    ("ppc", &["powerpc"]),
    ("ppc64", &["powerpc64"]),
    ("ppc64le", &["powerpc64le"]),
    ("sparc", &["sun4", "sun4m"]),
    ("sparc64", &[]),
    ("arm", &["armeb", "armel"]),
    ("aarch64", &["arm64"]),
    ("mips", &["mipsel", "mipseb"]),
    ("sh", &[]),
    ("ia64", &[]),
    ("s390", &[]),
    ("s390x", &[]),
    ("alpha", &[]),
    ("hppa", &[]),
    ("rs6000", &[]),
    ("m68k", &[]),
    ("vax", &[]),
    ("riscv64", &[]),
    ("loongarch64", &[]),
    ("javascript", &[]),
    ("wasm32", &[]),
];

/// The name Cabal knows a system or architecture by, whichever of its names is given.
fn canonical_chirho(
    table_chirho: &[(&'static str, &[&str])],
    name_chirho: &str,
) -> Option<&'static str> {
    let name_chirho = name_chirho.to_ascii_lowercase();
    table_chirho
        .iter()
        .find(|(canonical_chirho, aliases_chirho)| {
            *canonical_chirho == name_chirho || aliases_chirho.contains(&name_chirho.as_str())
        })
        .map(|(canonical_chirho, _)| *canonical_chirho)
}

/// What the conditions of one evaluation are tested against.
pub(super) struct TestsChirho<'a> {
    /// Cabal's own names, as [`TestsChirho::new_chirho`] found them.
    system_chirho: &'static str,
    architecture_chirho: &'static str,
    /// Every flag the file declares, in lower case, with its value.
    flags_chirho: &'a [(String, bool)],
}

impl<'a> TestsChirho<'a> {
    pub(super) fn new_chirho(
        system_chirho: &str,
        architecture_chirho: &str,
        flags_chirho: &'a [(String, bool)],
    ) -> Result<Self, CabalErrorChirho> {
        let unknown_chirho = |what_chirho: &str, name_chirho: &str| CabalErrorChirho {
            line_chirho: 0,
            message_chirho: format!("the {what_chirho} {name_chirho} is not one Cabal knows"),
        };
        Ok(Self {
            system_chirho: canonical_chirho(SYSTEMS_CHIRHO, system_chirho)
                .ok_or_else(|| unknown_chirho("operating system", system_chirho))?,
            architecture_chirho: canonical_chirho(ARCHITECTURES_CHIRHO, architecture_chirho)
                .ok_or_else(|| unknown_chirho("architecture", architecture_chirho))?,
            flags_chirho,
        })
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum TokenChirho<'a> {
    OpenChirho,
    CloseChirho,
    NotChirho,
    AndChirho,
    OrChirho,
    WordChirho(&'a str),
}

fn tokens_chirho(text_chirho: &str) -> Vec<TokenChirho<'_>> {
    const PUNCTUATION_CHIRHO: [char; 6] = [' ', '(', ')', '!', '&', '|'];
    let mut tokens_chirho = Vec::new();
    let mut rest_chirho = text_chirho.trim_start();
    while let Some(first_chirho) = rest_chirho.chars().next() {
        let (token_chirho, length_chirho) = if rest_chirho.starts_with("&&") {
            (TokenChirho::AndChirho, 2)
        } else if rest_chirho.starts_with("||") {
            (TokenChirho::OrChirho, 2)
        } else {
            match first_chirho {
                '(' => (TokenChirho::OpenChirho, 1),
                ')' => (TokenChirho::CloseChirho, 1),
                '!' => (TokenChirho::NotChirho, 1),
                // A single `&` or `|` is no operator: it becomes a word no rule accepts.
                '&' | '|' => (TokenChirho::WordChirho(&rest_chirho[..1]), 1),
                _ => {
                    let length_chirho = rest_chirho
                        .find(PUNCTUATION_CHIRHO)
                        .unwrap_or(rest_chirho.len());
                    (
                        TokenChirho::WordChirho(&rest_chirho[..length_chirho]),
                        length_chirho,
                    )
                }
            }
        };
        tokens_chirho.push(token_chirho);
        rest_chirho = rest_chirho[length_chirho..].trim_start();
    }
    tokens_chirho
}

struct ParserChirho<'a, 't> {
    tokens_chirho: Vec<TokenChirho<'a>>,
    position_chirho: usize,
    line_chirho: u32,
    tests_chirho: &'t TestsChirho<'t>,
}

impl<'a> ParserChirho<'a, '_> {
    fn error_chirho(&self, message_chirho: String) -> CabalErrorChirho {
        CabalErrorChirho {
            line_chirho: self.line_chirho,
            message_chirho,
        }
    }

    fn next_chirho(&mut self) -> Option<TokenChirho<'a>> {
        let token_chirho = self.tokens_chirho.get(self.position_chirho).copied();
        self.position_chirho += usize::from(token_chirho.is_some());
        token_chirho
    }

    fn take_chirho(&mut self, token_chirho: TokenChirho<'_>) -> bool {
        let found_chirho = self.tokens_chirho.get(self.position_chirho) == Some(&token_chirho);
        self.position_chirho += usize::from(found_chirho);
        found_chirho
    }

    /// Both sides are always read, so a fault in either is reported whatever the other
    /// one says.
    fn or_chirho(&mut self) -> Result<bool, CabalErrorChirho> {
        let mut value_chirho = self.and_chirho()?;
        while self.take_chirho(TokenChirho::OrChirho) {
            let right_chirho = self.and_chirho()?;
            value_chirho = value_chirho || right_chirho;
        }
        Ok(value_chirho)
    }

    fn and_chirho(&mut self) -> Result<bool, CabalErrorChirho> {
        let mut value_chirho = self.not_chirho()?;
        while self.take_chirho(TokenChirho::AndChirho) {
            let right_chirho = self.not_chirho()?;
            value_chirho = value_chirho && right_chirho;
        }
        Ok(value_chirho)
    }

    fn not_chirho(&mut self) -> Result<bool, CabalErrorChirho> {
        if self.take_chirho(TokenChirho::NotChirho) {
            return Ok(!self.not_chirho()?);
        }
        match self.next_chirho() {
            Some(TokenChirho::OpenChirho) => {
                let value_chirho = self.or_chirho()?;
                if !self.take_chirho(TokenChirho::CloseChirho) {
                    return Err(self.error_chirho("a parenthesis is not closed".to_owned()));
                }
                Ok(value_chirho)
            }
            Some(TokenChirho::WordChirho(word_chirho)) => self.test_chirho(word_chirho),
            _ => Err(self.error_chirho("a test is missing in the condition".to_owned())),
        }
    }

    fn test_chirho(&mut self, word_chirho: &str) -> Result<bool, CabalErrorChirho> {
        let test_chirho = word_chirho.to_ascii_lowercase();
        match test_chirho.as_str() {
            "true" => return Ok(true),
            "false" => return Ok(false),
            "flag" | "os" | "arch" => {}
            _ => {
                return Err(self.error_chirho(format!("the test {word_chirho} is not supported")));
            }
        }
        let argument_chirho = match (self.next_chirho(), self.next_chirho(), self.next_chirho()) {
            (
                Some(TokenChirho::OpenChirho),
                Some(TokenChirho::WordChirho(argument_chirho)),
                Some(TokenChirho::CloseChirho),
            ) => argument_chirho,
            _ => {
                return Err(
                    self.error_chirho(format!("{test_chirho} needs one name in parentheses"))
                );
            }
        };
        match test_chirho.as_str() {
            "flag" => {
                let name_chirho = argument_chirho.to_ascii_lowercase();
                self.tests_chirho
                    .flags_chirho
                    .iter()
                    .find(|(declared_chirho, _)| *declared_chirho == name_chirho)
                    .map(|(_, value_chirho)| *value_chirho)
                    .ok_or_else(|| {
                        self.error_chirho(format!("the flag {argument_chirho} is not declared"))
                    })
            }
            "os" => canonical_chirho(SYSTEMS_CHIRHO, argument_chirho)
                .map(|system_chirho| system_chirho == self.tests_chirho.system_chirho)
                .ok_or_else(|| {
                    self.error_chirho(format!(
                        "the operating system {argument_chirho} is not one Cabal knows"
                    ))
                }),
            _ => canonical_chirho(ARCHITECTURES_CHIRHO, argument_chirho)
                .map(|architecture_chirho| {
                    architecture_chirho == self.tests_chirho.architecture_chirho
                })
                .ok_or_else(|| {
                    self.error_chirho(format!(
                        "the architecture {argument_chirho} is not one Cabal knows"
                    ))
                }),
        }
    }
}

/// Whether the condition written after `if` or `elif` on `line_chirho` holds.
pub(super) fn holds_chirho(
    text_chirho: &str,
    line_chirho: u32,
    tests_chirho: &TestsChirho<'_>,
) -> Result<bool, CabalErrorChirho> {
    let mut parser_chirho = ParserChirho {
        tokens_chirho: tokens_chirho(text_chirho),
        position_chirho: 0,
        line_chirho,
        tests_chirho,
    };
    let value_chirho = parser_chirho.or_chirho()?;
    if parser_chirho.position_chirho != parser_chirho.tokens_chirho.len() {
        return Err(parser_chirho.error_chirho("the condition goes on after its end".to_owned()));
    }
    Ok(value_chirho)
}
