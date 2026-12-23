-- For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

-- The tokens of GHC 9.14.1's grammar (`compiler/GHC/Parser.y`), in GHC's order: the
-- order decides which reduction is a state's default, and so what a syntax error does
-- first. Names of tokens and nonterminals in these files are GHC's, so that the grammar
-- can be compared with its original line by line.
-- workflow: next-pipeline-chirho/front-end-chirho/parse-chirho (grammar)

%start module
%start signature
%start importdecl
%start e_stmt
%start topdecl
%start exp
%start pat
%start sigdecl
%start maybe_stmt
%start identifier
%start ktype
%start backpack
%partial header

%token '_'                     { ITunderscoreChirho }
%token 'as'                    { ITasChirho }
%token 'case'                  { ITcaseChirho }
%token 'class'                 { ITclassChirho }
%token 'data'                  { ITdataChirho }
%token 'default'               { ITdefaultChirho }
%token 'deriving'              { ITderivingChirho }
%token 'else'                  { ITelseChirho }
%token 'hiding'                { IThidingChirho }
%token 'if'                    { ITifChirho }
%token 'import'                { ITimportChirho }
%token 'in'                    { ITinChirho }
%token 'infix'                 { ITinfixChirho }
%token 'infixl'                { ITinfixlChirho }
%token 'infixr'                { ITinfixrChirho }
%token 'instance'              { ITinstanceChirho }
%token 'let'                   { ITletChirho }
%token 'module'                { ITmoduleChirho }
%token 'newtype'               { ITnewtypeChirho }
%token 'of'                    { ITofChirho }
%token 'qualified'             { ITqualifiedChirho }
%token 'then'                  { ITthenChirho }
%token 'type'                  { ITtypeChirho }
%token 'where'                 { ITwhereChirho }
%token 'forall'                { ITforallChirho }
%token 'foreign'               { ITforeignChirho }
%token 'export'                { ITexportChirho }
%token 'label'                 { ITlabelChirho }
%token 'dynamic'               { ITdynamicChirho }
%token 'safe'                  { ITsafeChirho }
%token 'interruptible'         { ITinterruptibleChirho }
%token 'unsafe'                { ITunsafeChirho }
%token 'family'                { ITfamilyChirho }
%token 'role'                  { ITroleChirho }
%token 'stdcall'               { ITstdcallconvChirho }
%token 'ccall'                 { ITccallconvChirho }
%token 'capi'                  { ITcapiconvChirho }
%token 'prim'                  { ITprimcallconvChirho }
%token 'javascript'            { ITjavascriptcallconvChirho }
%token 'proc'                  { ITprocChirho }
%token 'rec'                   { ITrecChirho }
%token 'group'                 { ITgroupChirho }
%token 'by'                    { ITbyChirho }
%token 'using'                 { ITusingChirho }
%token 'pattern'               { ITpatternChirho }
%token 'static'                { ITstaticChirho }
%token 'stock'                 { ITstockChirho }
%token 'anyclass'              { ITanyclassChirho }
%token 'via'                   { ITviaChirho }
%token 'splice'                { ITspliceChirho }
%token 'quote'                 { ITquoteChirho }
%token 'unit'                  { ITunitChirho }
%token 'signature'             { ITsignatureChirho }
%token 'dependency'            { ITdependencyChirho }
%token '{-# INLINE'            { ITinlinePragChirho($$) }
%token '{-# OPAQUE'            { ITopaquePragChirho }
%token '{-# SPECIALISE'        { ITspecPragChirho }
%token '{-# SPECIALISE_INLINE' { ITspecInlinePragChirho($$) }
%token '{-# SOURCE'            { ITsourcePragChirho }
%token '{-# RULES'             { ITrulesPragChirho }
%token '{-# SCC'               { ITsccPragChirho }
%token '{-# DEPRECATED'        { ITdeprecatedPragChirho }
%token '{-# WARNING'           { ITwarningPragChirho }
%token '{-# UNPACK'            { ITunpackPragChirho }
%token '{-# NOUNPACK'          { ITnounpackPragChirho }
%token '{-# ANN'               { ITannPragChirho }
%token '{-# MINIMAL'           { ITminimalPragChirho }
%token '{-# CTYPE'             { ITctypeChirho }
%token '{-# OVERLAPPING'       { IToverlappingPragChirho }
%token '{-# OVERLAPPABLE'      { IToverlappablePragChirho }
%token '{-# OVERLAPS'          { IToverlapsPragChirho }
%token '{-# INCOHERENT'        { ITincoherentPragChirho }
%token '{-# COMPLETE'          { ITcompletePragChirho }
%token '#-}'                   { ITclosePragChirho }
%token '..'                    { ITdotdotChirho }
%token ':'                     { ITcolonChirho }
%token '::'                    { ITdcolonChirho }
%token '='                     { ITequalChirho }
%token '\\'                    { ITlamChirho }
%token 'lcase'                 { ITlcaseChirho }
%token 'lcases'                { ITlcasesChirho }
%token '|'                     { ITvbarChirho }
%token '<-'                    { ITlarrowChirho }
%token '->'                    { ITrarrowChirho }
%token '->.'                   { ITlollyChirho }
%token TIGHT_INFIX_AT          { ITatChirho }
%token '=>'                    { ITdarrowChirho }
%token '-'                     { ITminusChirho }
%token PREFIX_TILDE            { ITtildeChirho }
%token PREFIX_BANG             { ITbangChirho }
%token PREFIX_MINUS            { ITprefixminusChirho }
%token '*'                     { ITstarChirho }
%token '-<'                    { ITlarrowtailChirho }
%token '>-'                    { ITrarrowtailChirho }
%token '-<<'                   { ITLarrowtailChirho }
%token '>>-'                   { ITRarrowtailChirho }
%token '.'                     { ITdotChirho }
%token PREFIX_PROJ             { ITprojChirho(true) }
%token TIGHT_INFIX_PROJ        { ITprojChirho(false) }
%token PREFIX_AT               { ITtypeAppChirho }
%token PREFIX_PERCENT          { ITpercentChirho }
%token '{'                     { ITocurlyChirho }
%token '}'                     { ITccurlyChirho }
%token vocurly                 { ITvocurlyChirho }
%token vccurly                 { ITvccurlyChirho }
%token '['                     { ITobrackChirho }
%token ']'                     { ITcbrackChirho }
%token '('                     { IToparenChirho }
%token ')'                     { ITcparenChirho }
%token '(#'                    { IToubxparenChirho }
%token '#)'                    { ITcubxparenChirho }
%token '(|'                    { IToparenbarChirho }
%token '|)'                    { ITcparenbarChirho }
%token ';'                     { ITsemiChirho }
%token ','                     { ITcommaChirho }
%token '`'                     { ITbackquoteChirho }
%token SIMPLEQUOTE             { ITsimpleQuoteChirho }
%token VARID                   { ITvaridChirho($$) }
%token CONID                   { ITconidChirho($$) }
%token VARSYM                  { ITvarsymChirho($$) }
%token CONSYM                  { ITconsymChirho($$) }
%token QVARID                  { ITqvaridChirho($$) }
%token QCONID                  { ITqconidChirho($$) }
%token QVARSYM                 { ITqvarsymChirho($$) }
%token QCONSYM                 { ITqconsymChirho($$) }
%token DO                      { ITdoChirho($$) }
%token MDO                     { ITmdoChirho($$) }
%token IPDUPVARID              { ITdupipvaridChirho($$) }
%token LABELVARID              { ITlabelvaridChirho($$) }
%token CHAR                    { ITcharChirho($$) }
%token STRING                  { ITstringChirho($$) }
%token STRING_MULTI            { ITstringMultiChirho($$) }
%token INTEGER                 { ITintegerChirho($$) }
%token RATIONAL                { ITrationalChirho($$) }
%token PRIMCHAR                { ITprimcharChirho($$) }
%token PRIMSTRING              { ITprimstringChirho($$) }
%token PRIMINTEGER             { ITprimintChirho($$) }
%token PRIMWORD                { ITprimwordChirho($$) }
%token PRIMINTEGER8            { ITprimint8Chirho($$) }
%token PRIMINTEGER16           { ITprimint16Chirho($$) }
%token PRIMINTEGER32           { ITprimint32Chirho($$) }
%token PRIMINTEGER64           { ITprimint64Chirho($$) }
%token PRIMWORD8               { ITprimword8Chirho($$) }
%token PRIMWORD16              { ITprimword16Chirho($$) }
%token PRIMWORD32              { ITprimword32Chirho($$) }
%token PRIMWORD64              { ITprimword64Chirho($$) }
%token PRIMFLOAT               { ITprimfloatChirho($$) }
%token PRIMDOUBLE              { ITprimdoubleChirho($$) }
%token '[|'                    { ITopenExpQuoteChirho }
%token '[p|'                   { ITopenPatQuoteChirho }
%token '[t|'                   { ITopenTypQuoteChirho }
%token '[d|'                   { ITopenDecQuoteChirho }
%token '|]'                    { ITcloseQuoteChirho }
%token '[||'                   { ITopenTExpQuoteChirho }
%token '||]'                   { ITcloseTExpQuoteChirho }
%token PREFIX_DOLLAR           { ITdollarChirho }
%token PREFIX_DOLLAR_DOLLAR    { ITdollardollarChirho }
%token TH_TY_QUOTE             { ITtyQuoteChirho }
%token TH_QUASIQUOTE           { ITquasiQuoteChirho($$) }
%token TH_QQUASIQUOTE          { ITqQuasiQuoteChirho($$) }
