// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! What the front end reports: the constructors of GHC's `PsMessage`
//! (`compiler/GHC/Parser/Errors/Types.hs`) that mean an error, under GHC's names and with
//! GHC's codes (`compiler/GHC/Types/Error/Codes.hs`). The words are ours.
//! workflow: next-pipeline-chirho/front-end-chirho/parse-chirho (messages)

use haskelujah_span_chirho::SpanChirho;

macro_rules! parser_errors_chirho {
    ($($name_chirho:ident = $code_chirho:literal, $text_chirho:literal;)+) => {
        #[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
        pub enum PsErrorChirho {
            $($name_chirho,)+
        }

        impl PsErrorChirho {
            pub const ALL_CHIRHO: &'static [Self] = &[$(Self::$name_chirho,)+];

            /// The number GHC prints as `[GHC-nnnnn]`.
            pub const fn code_chirho(self) -> u32 {
                match self {
                    $(Self::$name_chirho => $code_chirho,)+
                }
            }

            pub const fn text_chirho(self) -> &'static str {
                match self {
                    $(Self::$name_chirho => $text_chirho,)+
                }
            }
        }
    };
}

parser_errors_chirho! {
    PsErrLexerChirho = 21231, "lexical error";
    PsErrParseChirho = 58481, "parse error";
    PsErrTypeAppWithoutSpaceChirho = 84077, "a type application needs a space before `@`";
    PsErrLazyPatWithoutSpaceChirho = 27207, "a lazy pattern needs a space before `~`";
    PsErrBangPatWithoutSpaceChirho = 95644, "a bang pattern needs a space before `!`";
    PsErrInvalidInfixHoleChirho = 45106, "an underscore in backquotes is not an operator here";
    PsErrExpectedHyphenChirho = 44524, "a phase range is written with a hyphen";
    PsErrSpaceInSCCChirho = 76176, "the name of a cost centre has no spaces";
    PsErrEmptyDoubleQuotesChirho = 11861, "nothing is quoted between two single quotes";
    PsErrLambdaCaseChirho = 51179, "`\\case` needs LambdaCase";
    PsErrEmptyLambdaChirho = 71614, "a lambda needs at least one pattern";
    PsErrLinearFunctionChirho = 31574, "a linear arrow needs LinearTypes";
    PsErrMultiWayIfChirho = 28985, "an `if` with guards needs MultiWayIf";
    PsErrOverloadedRecordUpdateNotEnabledChirho = 82135, "updating a nested field needs OverloadedRecordUpdate";
    PsErrNumUnderscoresChirho = 62330, "underscores in numbers need NumericUnderscores";
    PsErrIllegalBangPatternChirho = 79767, "a bang pattern needs BangPatterns";
    PsErrOverloadedRecordDotInvalidChirho = 26832, "a record dot stands in the wrong place";
    PsErrIllegalPatSynExportChirho = 89515, "the export of a pattern synonym needs PatternSynonyms";
    PsErrOverloadedRecordUpdateNoQualifiedFieldsChirho = 94863, "an overloaded record update takes no qualified fields";
    PsErrExplicitForallChirho = 25955, "`forall` needs ExplicitForAll";
    PsErrIllegalQualifiedDoChirho = 40280, "a qualified `do` needs QualifiedDo";
    PsErrQualifiedDoInCmdChirho = 54089, "a command has no qualified `do`";
    PsErrRecordSyntaxInPatSynDeclChirho = 28021, "a pattern synonym's own pattern may not be a record here";
    PsErrEmptyWhereInPatSynDeclChirho = 13248, "the `where` of a pattern synonym may not be empty";
    PsErrInvalidWhereBindInPatSynDeclChirho = 24737, "the `where` of a pattern synonym must bind the synonym's own name";
    PsErrNoSingleWhereBindInPatSynDeclChirho = 65536, "the `where` of a pattern synonym must hold a single binding";
    PsErrDeclSpliceNotAtTopLevelChirho = 8451, "a declaration splice stands only at the top level";
    PsErrMultipleNamesInStandaloneKindSignatureChirho = 42569, "a kind signature is for one name";
    PsErrIllegalExplicitNamespaceChirho = 47007, "a namespace keyword needs ExplicitNamespaces";
    PsErrUnallowedPragmaChirho = 85314, "a pragma stands where none may";
    PsErrImportPostQualifiedChirho = 87491, "`qualified` after the module name needs ImportQualifiedPost";
    PsErrImportQualifiedTwiceChirho = 5661, "`qualified` is written twice";
    PsErrSpliceOrQuoteTwiceChirho = 26105, "`splice` or `quote` is written twice";
    PsErrIllegalImportBundleFormChirho = 81284, "an import list bundles no wildcard with names";
    PsErrInvalidRuleActivationMarkerChirho = 50396, "only `~` marks the phases of a rule";
    PsErrMissingBlockChirho = 16849, "a block is missing";
    PsErrUnsupportedBoxedSumExprChirho = 9550, "a sum is written with `(#` and `#)`";
    PsErrUnsupportedBoxedSumPatChirho = 16863, "a sum pattern is written with `(#` and `#)`";
    PsErrUnexpectedQualifiedConstructorChirho = 73413, "a constructor being declared has no module";
    PsErrTupleSectionInPatChirho = 9646, "a tuple pattern has every component";
    PsErrOpFewArgsChirho = 24180, "an operator is given too few arguments";
    PsErrVarForTyConChirho = 18208, "a type constructor is expected, not a variable";
    PsErrMalformedEntityStringChirho = 26204, "the entity string of a foreign declaration is malformed";
    PsErrDotsInRecordUpdateChirho = 70712, "a record update has no `..`";
    PsErrInvalidDataConChirho = 46574, "a data constructor cannot be made of this type";
    PsErrInvalidInfixDataConChirho = 30670, "an infix data constructor cannot be made of this type";
    PsErrIllegalPromotionQuoteDataConChirho = 80236, "a data constructor being declared has no tick";
    PsErrUnpackDataConChirho = 40845, "UNPACK belongs to a field";
    PsErrUnexpectedKindAppInDataConChirho = 83653, "a data constructor being declared takes no kind application";
    PsErrInvalidRecordConChirho = 8195, "a record pattern needs a constructor";
    PsErrIllegalUnboxedStringInPatChirho = 69925, "a primitive string is not a pattern";
    PsErrIllegalUnboxedFloatingLitInPatChirho = 76595, "a primitive floating number is not a pattern";
    PsErrDoNotationInPatChirho = 6446, "a `do` is not a pattern";
    PsErrIfThenElseInPatChirho = 45696, "an `if` is not a pattern";
    PsErrCaseInPatChirho = 53786, "a `case` is not a pattern";
    PsErrLetInPatChirho = 78892, "a `let` is not a pattern";
    PsErrLambdaInPatChirho = 482, "a lambda is not a pattern";
    PsErrArrowExprInPatChirho = 4584, "a `proc` is not a pattern";
    PsErrArrowCmdInPatChirho = 98980, "an arrow command is not a pattern";
    PsErrArrowCmdInExprChirho = 66043, "an arrow command stands where an expression belongs";
    PsErrOrPatInExprChirho = 66718, "an or-pattern stands where an expression belongs";
    PsErrLambdaCmdInFunAppCmdChirho = 12178, "a lambda command as an argument needs BlockArguments";
    PsErrCaseCmdInFunAppCmdChirho = 92971, "a `case` command as an argument needs BlockArguments";
    PsErrIfCmdInFunAppCmdChirho = 97005, "an `if` command as an argument needs BlockArguments";
    PsErrLetCmdInFunAppCmdChirho = 70526, "a `let` command as an argument needs BlockArguments";
    PsErrDoCmdInFunAppCmdChirho = 77808, "a `do` command as an argument needs BlockArguments";
    PsErrDoInFunAppExprChirho = 52095, "a `do` as an argument needs BlockArguments";
    PsErrMDoInFunAppExprChirho = 67630, "an `mdo` as an argument needs BlockArguments";
    PsErrLambdaInFunAppExprChirho = 6074, "a lambda as an argument needs BlockArguments";
    PsErrCaseInFunAppExprChirho = 25037, "a `case` as an argument needs BlockArguments";
    PsErrLetInFunAppExprChirho = 90355, "a `let` as an argument needs BlockArguments";
    PsErrIfInFunAppExprChirho = 1239, "an `if` as an argument needs BlockArguments";
    PsErrProcInFunAppExprChirho = 4807, "a `proc` as an argument needs BlockArguments";
    PsErrMalformedTyOrClDeclChirho = 47568, "the head of a type or class declaration is malformed";
    PsErrIllegalWhereInDataDeclChirho = 36952, "constructors after `where` need GADTSyntax";
    PsErrIllegalDataTypeContextChirho = 87429, "the context of a data type needs DatatypeContexts";
    PsErrPrimStringInvalidCharChirho = 43080, "a primitive string holds bytes only";
    PsErrSuffixATChirho = 33856, "`@` after a name needs a pattern right after it";
    PsErrPrecedenceOutOfRangeChirho = 25078, "a precedence is between 0 and 9";
    PsErrSemiColonsInCondExprChirho = 75254, "a semicolon in an `if` needs DoAndIfThenElse";
    PsErrSemiColonsInCondCmdChirho = 18910, "a semicolon in an `if` command needs DoAndIfThenElse";
    PsErrAtInPatPosChirho = 8382, "`@` with a name before it is a pattern, not an expression";
    PsErrParseErrorOnInputChirho = 66418, "parse error on this name";
    PsErrMalformedDeclChirho = 85316, "the head of a declaration is malformed";
    PsErrNotADataConChirho = 25742, "this is not a data constructor";
    PsErrInferredTypeVarNotAllowedChirho = 57342, "an inferred type variable may not stand here";
    PsErrIllegalTraditionalRecordSyntaxChirho = 65719, "record syntax needs TraditionalRecordSyntax";
    PsErrParseErrorInCmdChirho = 3790, "parse error in a command";
    PsErrInPatChirho = 7626, "parse error in a pattern";
    PsErrIllegalRoleNameChirho = 9009, "a role is nominal, representational or phantom";
    PsErrInvalidTypeSignatureChirho = 94426, "a type signature is for variables";
    PsErrUnexpectedTypeInDeclChirho = 77878, "a type stands where a type variable belongs";
    PsErrInvalidPackageNameChirho = 21926, "this is not the name of a package";
    PsErrParseRightOpSectionInPatChirho = 72516, "a section is not a pattern";
    PsErrIllegalGadtRecordMultiplicityChirho = 37475, "the arrow after a record in a constructor signature is `->`";
    PsErrInvalidCApiImportChirho = 72744, "`capi` wrappers are for imports that name a function";
    PsErrMultipleConForNewtypeChirho = 5380, "a newtype has exactly one constructor";
    PsErrUnicodeCharLooksLikeChirho = 31623, "a typographic quotation mark stands where a plain one belongs";
    PsErrInvalidPunChirho = 52943, "this notation has another meaning without ListTuplePuns";
    PsErrIllegalOrPatChirho = 29847, "an or-pattern needs OrPatterns";
    PsErrTypeSyntaxInPatChirho = 32181, "type notation stands in a pattern";
    PsErrSpecExprMultipleTypeAscriptionChirho = 62037, "a specialised expression has one type";
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct PsMessageChirho {
    pub span_chirho: SpanChirho,
    pub error_chirho: PsErrorChirho,
    /// The name, the text or the kind of failure the message is about.
    pub detail_chirho: Option<String>,
}

impl std::fmt::Display for PsMessageChirho {
    fn fmt(&self, f_chirho: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f_chirho,
            "[GHC-{:05}] {}",
            self.error_chirho.code_chirho(),
            self.error_chirho.text_chirho()
        )?;
        match &self.detail_chirho {
            Some(detail_chirho) => write!(f_chirho, ": {detail_chirho}"),
            None => Ok(()),
        }
    }
}

/// Reading stopped at an error that nothing can follow. The parser's state holds it, with
/// the errors before it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ParseFailedChirho;

pub type PResultChirho<T> = Result<T, ParseFailedChirho>;
