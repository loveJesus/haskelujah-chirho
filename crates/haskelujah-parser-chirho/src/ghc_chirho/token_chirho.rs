// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! GHC's tokens (`Token` in `compiler/GHC/Parser/Lexer.x`), under GHC's names, with the
//! tables of reserved words and reserved operators. The source text GHC keeps in tokens,
//! and whether Unicode syntax was used, are left out: nothing here reads them.
//! workflow: next-pipeline-chirho/front-end-chirho/parse-chirho (tokens)

use std::rc::Rc;

use haskelujah_flags_chirho::extension_chirho::ExtensionChirho;
use haskelujah_span_chirho::SpanChirho;
use haskelujah_syntax_chirho::hs_chirho::{
    FractionalLitChirho, HsTextChirho, InlineSpecChirho, IntegralLitChirho, RuleMatchInfoChirho,
    SymbolChirho,
};
use num_bigint::BigInt;

/// `[quoter| text |]`, the quoter with its module when it has one.
#[derive(Clone, PartialEq, Debug)]
pub struct QuasiQuoteChirho {
    pub module_chirho: Option<SymbolChirho>,
    pub quoter_chirho: SymbolChirho,
    pub quoter_span_chirho: SpanChirho,
    pub text_chirho: HsTextChirho,
    pub text_span_chirho: SpanChirho,
}

#[derive(Clone, PartialEq, Debug)]
pub enum TokenChirho {
    ITasChirho,
    ITcaseChirho,
    ITclassChirho,
    ITdataChirho,
    ITdefaultChirho,
    ITderivingChirho,
    ITdoChirho(Option<SymbolChirho>),
    ITelseChirho,
    IThidingChirho,
    ITforeignChirho,
    ITifChirho,
    ITimportChirho,
    ITinChirho,
    ITinfixChirho,
    ITinfixlChirho,
    ITinfixrChirho,
    ITinstanceChirho,
    ITletChirho,
    ITmoduleChirho,
    ITnewtypeChirho,
    ITofChirho,
    ITqualifiedChirho,
    ITthenChirho,
    ITtypeChirho,
    ITwhereChirho,
    ITforallChirho,
    ITexportChirho,
    ITlabelChirho,
    ITdynamicChirho,
    ITsafeChirho,
    ITinterruptibleChirho,
    ITunsafeChirho,
    ITstdcallconvChirho,
    ITccallconvChirho,
    ITcapiconvChirho,
    ITprimcallconvChirho,
    ITjavascriptcallconvChirho,
    ITmdoChirho(Option<SymbolChirho>),
    ITfamilyChirho,
    ITroleChirho,
    ITgroupChirho,
    ITbyChirho,
    ITusingChirho,
    ITpatternChirho,
    ITstaticChirho,
    ITstockChirho,
    ITanyclassChirho,
    ITviaChirho,
    ITunitChirho,
    ITsignatureChirho,
    ITdependencyChirho,
    ITinlinePragChirho((InlineSpecChirho, RuleMatchInfoChirho)),
    ITopaquePragChirho,
    ITspecPragChirho,
    /// Whether the specialised copy is inlined.
    ITspecInlinePragChirho(bool),
    ITsourcePragChirho,
    ITrulesPragChirho,
    ITwarningPragChirho,
    ITdeprecatedPragChirho,
    ITsccPragChirho,
    ITunpackPragChirho,
    ITnounpackPragChirho,
    ITannPragChirho,
    ITcompletePragChirho,
    ITclosePragChirho,
    ITminimalPragChirho,
    IToverlappablePragChirho,
    IToverlappingPragChirho,
    IToverlapsPragChirho,
    ITincoherentPragChirho,
    ITctypeChirho,
    /// Ends the reading of a `#line` inside a comment; the grammar never sees it.
    ITcommentLinePragChirho,
    ITdotdotChirho,
    ITcolonChirho,
    ITdcolonChirho,
    ITequalChirho,
    ITlamChirho,
    ITlcaseChirho,
    ITlcasesChirho,
    ITvbarChirho,
    ITlarrowChirho,
    ITrarrowChirho,
    ITdarrowChirho,
    ITlollyChirho,
    ITminusChirho,
    ITprefixminusChirho,
    ITbangChirho,
    ITtildeChirho,
    ITatChirho,
    ITtypeAppChirho,
    ITpercentChirho,
    ITstarChirho,
    ITdotChirho,
    /// `.x` as a field: true before a name (`(.x)`), false after a record (`r.x`).
    ITprojChirho(bool),
    ITocurlyChirho,
    ITccurlyChirho,
    ITvocurlyChirho,
    ITvccurlyChirho,
    ITobrackChirho,
    ITcbrackChirho,
    IToparenChirho,
    ITcparenChirho,
    IToubxparenChirho,
    ITcubxparenChirho,
    ITsemiChirho,
    ITcommaChirho,
    ITunderscoreChirho,
    ITbackquoteChirho,
    ITsimpleQuoteChirho,
    ITvaridChirho(SymbolChirho),
    ITconidChirho(SymbolChirho),
    ITvarsymChirho(SymbolChirho),
    ITconsymChirho(SymbolChirho),
    ITqvaridChirho((SymbolChirho, SymbolChirho)),
    ITqconidChirho((SymbolChirho, SymbolChirho)),
    ITqvarsymChirho((SymbolChirho, SymbolChirho)),
    ITqconsymChirho((SymbolChirho, SymbolChirho)),
    ITdupipvaridChirho(SymbolChirho),
    ITlabelvaridChirho(HsTextChirho),
    ITcharChirho(u32),
    ITstringChirho(HsTextChirho),
    ITstringMultiChirho(HsTextChirho),
    ITintegerChirho(IntegralLitChirho),
    ITrationalChirho(FractionalLitChirho),
    ITprimcharChirho(u32),
    ITprimstringChirho(Rc<[u8]>),
    ITprimintChirho(BigInt),
    ITprimwordChirho(BigInt),
    ITprimint8Chirho(BigInt),
    ITprimint16Chirho(BigInt),
    ITprimint32Chirho(BigInt),
    ITprimint64Chirho(BigInt),
    ITprimword8Chirho(BigInt),
    ITprimword16Chirho(BigInt),
    ITprimword32Chirho(BigInt),
    ITprimword64Chirho(BigInt),
    ITprimfloatChirho(FractionalLitChirho),
    ITprimdoubleChirho(FractionalLitChirho),
    ITopenExpQuoteChirho,
    ITopenPatQuoteChirho,
    ITopenDecQuoteChirho,
    ITopenTypQuoteChirho,
    ITcloseQuoteChirho,
    ITopenTExpQuoteChirho,
    ITcloseTExpQuoteChirho,
    ITdollarChirho,
    ITdollardollarChirho,
    ITtyQuoteChirho,
    ITquasiQuoteChirho(QuasiQuoteChirho),
    /// With the quoter's module: `[M.quoter| text |]`.
    ITqQuasiQuoteChirho(QuasiQuoteChirho),
    ITspliceChirho,
    ITquoteChirho,
    ITprocChirho,
    ITrecChirho,
    IToparenbarChirho,
    ITcparenbarChirho,
    ITlarrowtailChirho,
    ITrarrowtailChirho,
    ITLarrowtailChirho,
    ITRarrowtailChirho,
    ITeofChirho,
}

/// What the reserved words depend on.
pub struct ReservedChirho<'a> {
    pub on_chirho: &'a dyn Fn(ExtensionChirho) -> bool,
    /// The module is compiled under Safe Haskell, which has `import safe`.
    pub safe_imports_chirho: bool,
}

impl ReservedChirho<'_> {
    /// `reservedWordsFM`. `case` and `cases` are the lexer's to look at once more: they
    /// also depend on the token before them.
    pub fn word_chirho(&self, text_chirho: &str) -> Option<TokenChirho> {
        use ExtensionChirho as E;
        use TokenChirho::*;
        let when_chirho = |extension_chirho, token_chirho| {
            (self.on_chirho)(extension_chirho).then_some(token_chirho)
        };
        Some(match text_chirho {
            "_" => ITunderscoreChirho,
            "as" => ITasChirho,
            "case" => ITcaseChirho,
            "cases" => return when_chirho(E::LambdaCaseChirho, ITlcasesChirho),
            "class" => ITclassChirho,
            "data" => ITdataChirho,
            "default" => ITdefaultChirho,
            "deriving" => ITderivingChirho,
            "do" => ITdoChirho(None),
            "else" => ITelseChirho,
            "hiding" => IThidingChirho,
            "if" => ITifChirho,
            "import" => ITimportChirho,
            "in" => ITinChirho,
            "infix" => ITinfixChirho,
            "infixl" => ITinfixlChirho,
            "infixr" => ITinfixrChirho,
            "instance" => ITinstanceChirho,
            "let" => ITletChirho,
            "module" => ITmoduleChirho,
            "newtype" => ITnewtypeChirho,
            "of" => ITofChirho,
            "qualified" => ITqualifiedChirho,
            "then" => ITthenChirho,
            "type" => ITtypeChirho,
            "where" => ITwhereChirho,
            "forall" => ITforallChirho,
            "mdo" => return when_chirho(E::RecursiveDoChirho, ITmdoChirho(None)),
            "family" => ITfamilyChirho,
            "role" => ITroleChirho,
            "pattern" => return when_chirho(E::PatternSynonymsChirho, ITpatternChirho),
            "static" => return when_chirho(E::StaticPointersChirho, ITstaticChirho),
            "stock" => ITstockChirho,
            "anyclass" => ITanyclassChirho,
            "via" => ITviaChirho,
            "group" => return when_chirho(E::TransformListCompChirho, ITgroupChirho),
            "by" => return when_chirho(E::TransformListCompChirho, ITbyChirho),
            "using" => return when_chirho(E::TransformListCompChirho, ITusingChirho),
            "foreign" => return when_chirho(E::ForeignFunctionInterfaceChirho, ITforeignChirho),
            "export" => return when_chirho(E::ForeignFunctionInterfaceChirho, ITexportChirho),
            "label" => return when_chirho(E::ForeignFunctionInterfaceChirho, ITlabelChirho),
            "dynamic" => return when_chirho(E::ForeignFunctionInterfaceChirho, ITdynamicChirho),
            "safe" => {
                return (self.safe_imports_chirho
                    || (self.on_chirho)(E::ForeignFunctionInterfaceChirho))
                .then_some(ITsafeChirho);
            }
            "interruptible" => {
                return when_chirho(E::InterruptibleFFIChirho, ITinterruptibleChirho);
            }
            "unsafe" => return when_chirho(E::ForeignFunctionInterfaceChirho, ITunsafeChirho),
            "stdcall" => {
                return when_chirho(E::ForeignFunctionInterfaceChirho, ITstdcallconvChirho);
            }
            "ccall" => return when_chirho(E::ForeignFunctionInterfaceChirho, ITccallconvChirho),
            "capi" => return when_chirho(E::CApiFFIChirho, ITcapiconvChirho),
            "prim" => {
                return when_chirho(E::ForeignFunctionInterfaceChirho, ITprimcallconvChirho);
            }
            "javascript" => {
                return when_chirho(
                    E::ForeignFunctionInterfaceChirho,
                    ITjavascriptcallconvChirho,
                );
            }
            "unit" => ITunitChirho,
            "dependency" => ITdependencyChirho,
            "signature" => ITsignatureChirho,
            "rec" => {
                return ((self.on_chirho)(E::ArrowsChirho)
                    || (self.on_chirho)(E::RecursiveDoChirho))
                .then_some(ITrecChirho);
            }
            "proc" => return when_chirho(E::ArrowsChirho, ITprocChirho),
            "splice" => return when_chirho(E::ExplicitLevelImportsChirho, ITspliceChirho),
            "quote" => return when_chirho(E::ExplicitLevelImportsChirho, ITquoteChirho),
            _ => return None,
        })
    }

    /// `reservedSymsFM`.
    pub fn symbol_chirho(&self, text_chirho: &str) -> Option<TokenChirho> {
        use ExtensionChirho as E;
        use TokenChirho::*;
        let when_chirho = |extension_chirho, token_chirho| {
            (self.on_chirho)(extension_chirho).then_some(token_chirho)
        };
        let unicode_chirho =
            |token_chirho| (self.on_chirho)(E::UnicodeSyntaxChirho).then_some(token_chirho);
        let unicode_when_chirho = |extension_chirho, token_chirho| {
            ((self.on_chirho)(E::UnicodeSyntaxChirho) && (self.on_chirho)(extension_chirho))
                .then_some(token_chirho)
        };
        match text_chirho {
            ".." => Some(ITdotdotChirho),
            ":" => Some(ITcolonChirho),
            "::" => Some(ITdcolonChirho),
            "=" => Some(ITequalChirho),
            "\\" => Some(ITlamChirho),
            "|" => Some(ITvbarChirho),
            "<-" => Some(ITlarrowChirho),
            "->" => Some(ITrarrowChirho),
            "=>" => Some(ITdarrowChirho),
            "-" => (!(self.on_chirho)(E::LexicalNegationChirho)).then_some(ITminusChirho),
            "*" => when_chirho(E::StarIsTypeChirho, ITstarChirho),
            "-<" => when_chirho(E::ArrowsChirho, ITlarrowtailChirho),
            ">-" => when_chirho(E::ArrowsChirho, ITrarrowtailChirho),
            "-<<" => when_chirho(E::ArrowsChirho, ITLarrowtailChirho),
            ">>-" => when_chirho(E::ArrowsChirho, ITRarrowtailChirho),
            "∷" => unicode_chirho(ITdcolonChirho),
            "⇒" => unicode_chirho(ITdarrowChirho),
            "∀" => unicode_chirho(ITforallChirho),
            "→" => unicode_chirho(ITrarrowChirho),
            "←" => unicode_chirho(ITlarrowChirho),
            "⊸" => unicode_chirho(ITlollyChirho),
            "⤙" => unicode_when_chirho(E::ArrowsChirho, ITlarrowtailChirho),
            "⤚" => unicode_when_chirho(E::ArrowsChirho, ITrarrowtailChirho),
            "⤛" => unicode_when_chirho(E::ArrowsChirho, ITLarrowtailChirho),
            "⤜" => unicode_when_chirho(E::ArrowsChirho, ITRarrowtailChirho),
            "★" => unicode_when_chirho(E::StarIsTypeChirho, ITstarChirho),
            _ => None,
        }
    }
}
