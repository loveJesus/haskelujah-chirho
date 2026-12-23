-- For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

-- Names, operators and literals, from GHC 9.14.1's `Parser.y`.
-- workflow: next-pipeline-chirho/front-end-chirho/parse-chirho (grammar)

-- The methods a class wants defined.

name_boolformula_opt :: { LChirho<BooleanFormulaChirho<LNameChirho>> }
    : name_boolformula              { placed_chirho(@$, $1) }
    |                               { LChirho::no_place_chirho(BooleanFormulaChirho::AndChirho(Vec::new())) }

name_boolformula :: { BooleanFormulaChirho<LNameChirho> }
    : name_boolformula_and          { $1 }
    | name_boolformula_and '|' name_boolformula
                                    { BooleanFormulaChirho::OrChirho(vec![$1, $3]) }

name_boolformula_and :: { BooleanFormulaChirho<LNameChirho> }
    : name_boolformula_and_list     { BooleanFormulaChirho::AndChirho($1.into()) }

name_boolformula_and_list :: { VecDeque<BooleanFormulaChirho<LNameChirho>> }
    : name_boolformula_atom         { VecDeque::from([$1]) }
    | name_boolformula_atom ',' name_boolformula_and_list
                                    { front_chirho($1, $3) }

name_boolformula_atom :: { BooleanFormulaChirho<LNameChirho> }
    : '(' name_boolformula ')'      { $2 }
    | name_var                      { BooleanFormulaChirho::VarChirho($1) }

namelist :: { VecDeque<LNameChirho> }
    : name_var                      { VecDeque::from([$1]) }
    | name_var ',' namelist         { front_chirho($1, $3) }

name_var :: { LNameChirho }
    : var                           { $1 }
    | con                           { $1 }

-- Data constructors.

qcon :: { LNameChirho }
    : gen_qcon                      { $1 }
    | syscon                        { $1 }

gen_qcon :: { LNameChirho }
    : qconid                        { $1 }
    | '(' qconsym ')'               { placed_chirho(@$, $2.node_chirho) }

con :: { LNameChirho }
    : conid                         { $1 }
    | '(' consym ')'                { placed_chirho(@$, $2.node_chirho) }
    | syscon                        { $1 }

con_list :: { VecDeque<LNameChirho> }
    : con                           { VecDeque::from([$1]) }
    | con ',' con_list              { front_chirho($1, $3) }

qcon_list :: { VecDeque<LNameChirho> }
    : qcon                          { VecDeque::from([$1]) }
    | qcon ',' qcon_list            { front_chirho($1, $3) }

sysdcon_nolist :: { LNameChirho }
    : '(' commas ')'                { wired_name_chirho(@$, WiredThingChirho::TupleDataConChirho(BoxityChirho::BoxedChirho, $2 + 1)) }
    | '(#' '#)'                     { wired_name_chirho(@$, WiredThingChirho::TupleDataConChirho(BoxityChirho::UnboxedChirho, 0)) }
    | '(#' commas '#)'              { wired_name_chirho(@$, WiredThingChirho::TupleDataConChirho(BoxityChirho::UnboxedChirho, $2 + 1)) }

syscon :: { LNameChirho }
    : sysdcon                       { $1 }
    | '(' '->' ')'                  { wired_name_chirho(@$, WiredThingChirho::FunTyConChirho) }

sysdcon :: { LNameChirho }
    : sysdcon_nolist                { $1 }
    | '(' ')'                       { wired_name_chirho(@$, WiredThingChirho::TupleDataConChirho(BoxityChirho::BoxedChirho, 0)) }
    | '[' ']'                       { wired_name_chirho(@$, WiredThingChirho::NilDataConChirho) }

conop :: { LNameChirho }
    : consym                        { $1 }
    | '`' conid '`'                 { placed_chirho(@$, $2.node_chirho) }

qconop :: { LNameChirho }
    : qconsym                       { $1 }
    | '`' qconid '`'                { placed_chirho(@$, $2.node_chirho) }

-- Type constructors.

gtycon :: { LNameChirho }
    : ntgtycon                      { $1 }
    | '(' ')'                       { wired_name_chirho(@$, WiredThingChirho::TupleTyConChirho(BoxityChirho::BoxedChirho, 0)) }
    | '(#' '#)'                     { wired_name_chirho(@$, WiredThingChirho::TupleTyConChirho(BoxityChirho::UnboxedChirho, 0)) }
    | '[' ']'                       { wired_name_chirho(@$, WiredThingChirho::ListTyConChirho) }

ntgtycon :: { LNameChirho }
    : oqtycon                       { $1 }
    | '(' commas ')'
        { placed_chirho(@$, tuple_syntax_name_chirho(p_chirho, BoxityChirho::BoxedChirho, $2 + 1)) }
    | '(#' commas '#)'
        { placed_chirho(@$, tuple_syntax_name_chirho(p_chirho, BoxityChirho::UnboxedChirho, $2 + 1)) }
    | '(#' bars '#)'
        {
            require_lt_puns_chirho(p_chirho, @$);
            wired_name_chirho(@$, WiredThingChirho::SumTyConChirho($2 + 1))
        }
    | '(' '->' ')'                  { wired_name_chirho(@$, WiredThingChirho::FunTyConChirho) }

oqtycon :: { LNameChirho }
    : qtycon                        { $1 }
    | '(' qtyconsym ')'             { placed_chirho(@$, $2.node_chirho) }

oqtycon_no_varcon :: { LNameChirho }
    : qtycon                        { $1 }
    | '(' QCONSYM ')'               { qualified_chirho(@$, NameSpaceChirho::TcClsNameChirho, $2) }
    | '(' CONSYM ')'                { unqualified_chirho(@$, NameSpaceChirho::TcClsNameChirho, $2) }
    | '(' ':' ')'                   { wired_name_chirho(@$, WiredThingChirho::ConsDataConChirho) }

qtyconop :: { LNameChirho }
    : qtyconsym %shift              { $1 }
    | '`' qtycon '`'                { placed_chirho(@$, $2.node_chirho) }

qtycon :: { LNameChirho }
    : QCONID                        { qualified_chirho(@1, NameSpaceChirho::TcClsNameChirho, $1) }
    | tycon                         { $1 }

tycon :: { LNameChirho }
    : CONID                         { unqualified_chirho(@1, NameSpaceChirho::TcClsNameChirho, $1) }

qtyconsym :: { LNameChirho }
    : QCONSYM                       { qualified_chirho(@1, NameSpaceChirho::TcClsNameChirho, $1) }
    | QVARSYM                       { qualified_chirho(@1, NameSpaceChirho::TcClsNameChirho, $1) }
    | tyconsym                      { $1 }

tyconsym :: { LNameChirho }
    : CONSYM                        { unqualified_chirho(@1, NameSpaceChirho::TcClsNameChirho, $1) }
    | VARSYM                        { unqualified_chirho(@1, NameSpaceChirho::TcClsNameChirho, $1) }
    | ':'                           { wired_name_chirho(@1, WiredThingChirho::ConsDataConChirho) }
    | '-'                           { unqualified_chirho(@1, NameSpaceChirho::TcClsNameChirho, "-") }
    | '.'                           { unqualified_chirho(@1, NameSpaceChirho::TcClsNameChirho, ".") }

otycon :: { LNameChirho }
    : tycon                         { $1 }
    | '(' tyconsym ')'              { placed_chirho(@$, $2.node_chirho) }

-- Operators.

op :: { LNameChirho }
    : varop                         { $1 }
    | conop                         { $1 }
    | '->'                          { wired_name_chirho(@1, WiredThingChirho::FunTyConChirho) }

varop :: { LNameChirho }
    : varsym                        { $1 }
    | '`' varid '`'                 { placed_chirho(@$, $2.node_chirho) }

qop :: { InfixOpChirho }
    : qvarop                        { InfixOpChirho::NameChirho($1) }
    | qconop                        { InfixOpChirho::NameChirho($1) }
    | hole_op                       { $1 }

-- An operator that can begin a section: any but the minus.
qopm :: { InfixOpChirho }
    : qvaropm                       { InfixOpChirho::NameChirho($1) }
    | qconop                        { InfixOpChirho::NameChirho($1) }
    | hole_op                       { $1 }

hole_op :: { InfixOpChirho }
    : '`' '_' '`'                   { InfixOpChirho::HoleChirho(@$) }

qvarop :: { LNameChirho }
    : qvarsym                       { $1 }
    | '`' qvarid '`'                { placed_chirho(@$, $2.node_chirho) }

qvaropm :: { LNameChirho }
    : qvarsym_no_minus              { $1 }
    | '`' qvarid '`'                { placed_chirho(@$, $2.node_chirho) }

-- Type variables.

tyvar :: { LNameChirho }
    : tyvarid                       { $1 }

tyvarop :: { LNameChirho }
    : '`' tyvarid '`'               { placed_chirho(@$, $2.node_chirho) }

tyvarid :: { LNameChirho }
    : VARID                         { unqualified_chirho(@1, NameSpaceChirho::TvNameChirho, $1) }
    | special_id                    { unqualified_chirho(@1, NameSpaceChirho::TvNameChirho, $1) }
    | 'unsafe'                      { unqualified_chirho(@1, NameSpaceChirho::TvNameChirho, "unsafe") }
    | 'safe'                        { unqualified_chirho(@1, NameSpaceChirho::TvNameChirho, "safe") }
    | 'interruptible'               { unqualified_chirho(@1, NameSpaceChirho::TvNameChirho, "interruptible") }

-- Variables.

var :: { LNameChirho }
    : varid                         { $1 }
    | '(' varsym ')'                { placed_chirho(@$, $2.node_chirho) }

qvar :: { LNameChirho }
    : qvarid                        { $1 }
    | '(' varsym ')'                { placed_chirho(@$, $2.node_chirho) }
    | '(' qvarsym1 ')'              { placed_chirho(@$, $2.node_chirho) }

field :: { LChirho<FieldLabelChirho> }
    : varid                         { $1.map_chirho(|name_chirho| name_chirho.occ_chirho().text_chirho) }

qvarid :: { LNameChirho }
    : varid                         { $1 }
    | QVARID                        { qualified_chirho(@1, NameSpaceChirho::VarNameChirho, $1) }

varid :: { LNameChirho }
    : VARID                         { unqualified_chirho(@1, NameSpaceChirho::VarNameChirho, $1) }
    | special_id                    { unqualified_chirho(@1, NameSpaceChirho::VarNameChirho, $1) }
    | 'unsafe'                      { unqualified_chirho(@1, NameSpaceChirho::VarNameChirho, "unsafe") }
    | 'safe'                        { unqualified_chirho(@1, NameSpaceChirho::VarNameChirho, "safe") }
    | 'interruptible'               { unqualified_chirho(@1, NameSpaceChirho::VarNameChirho, "interruptible") }
    | 'family'                      { unqualified_chirho(@1, NameSpaceChirho::VarNameChirho, "family") }
    | 'role'                        { unqualified_chirho(@1, NameSpaceChirho::VarNameChirho, "role") }

qvarsym :: { LNameChirho }
    : varsym                        { $1 }
    | qvarsym1                      { $1 }

qvarsym_no_minus :: { LNameChirho }
    : varsym_no_minus               { $1 }
    | qvarsym1                      { $1 }

qvarsym1 :: { LNameChirho }
    : QVARSYM                       { qualified_chirho(@1, NameSpaceChirho::VarNameChirho, $1) }

varsym :: { LNameChirho }
    : varsym_no_minus               { $1 }
    | '-'                           { unqualified_chirho(@1, NameSpaceChirho::VarNameChirho, "-") }

varsym_no_minus :: { LNameChirho }
    : VARSYM                        { unqualified_chirho(@1, NameSpaceChirho::VarNameChirho, $1) }
    | special_sym                   { unqualified_chirho(@1, NameSpaceChirho::VarNameChirho, $1) }

-- Words that mean something in one place only, and are names elsewhere.

special_id :: { SymbolChirho }
    : 'as'                          { "as".into() }
    | 'qualified'                   { "qualified".into() }
    | 'hiding'                      { "hiding".into() }
    | 'export'                      { "export".into() }
    | 'label'                       { "label".into() }
    | 'dynamic'                     { "dynamic".into() }
    | 'stdcall'                     { "stdcall".into() }
    | 'ccall'                       { "ccall".into() }
    | 'capi'                        { "capi".into() }
    | 'prim'                        { "prim".into() }
    | 'javascript'                  { "javascript".into() }
    | 'group' %shift                { "group".into() }
    | 'stock'                       { "stock".into() }
    | 'anyclass'                    { "anyclass".into() }
    | 'via'                         { "via".into() }
    | 'unit'                        { "unit".into() }
    | 'dependency'                  { "dependency".into() }
    | 'signature'                   { "signature".into() }
    | 'quote'                       { "quote".into() }
    | 'splice'                      { "splice".into() }

special_sym :: { SymbolChirho }
    : '.'                           { ".".into() }
    | '*'                           { p_chirho.text_at_chirho(@1).into() }

-- Data constructors by their spelling.

qconid :: { LNameChirho }
    : conid                         { $1 }
    | QCONID                        { qualified_chirho(@1, NameSpaceChirho::DataNameChirho, $1) }

conid :: { LNameChirho }
    : CONID                         { unqualified_chirho(@1, NameSpaceChirho::DataNameChirho, $1) }

qconsym :: { LNameChirho }
    : consym                        { $1 }
    | QCONSYM                       { qualified_chirho(@1, NameSpaceChirho::DataNameChirho, $1) }

consym :: { LNameChirho }
    : CONSYM                        { unqualified_chirho(@1, NameSpaceChirho::DataNameChirho, $1) }
    | ':'                           { wired_name_chirho(@1, WiredThingChirho::ConsDataConChirho) }

-- Literals.

literal :: { HsLitChirho }
    : CHAR                          { HsLitChirho::HsCharChirho($1) }
    | STRING                        { HsLitChirho::HsStringChirho($1) }
    | STRING_MULTI                  { HsLitChirho::HsMultilineStringChirho($1) }
    | PRIMINTEGER                   { HsLitChirho::HsIntPrimChirho($1) }
    | PRIMWORD                      { HsLitChirho::HsWordPrimChirho($1) }
    | PRIMINTEGER8                  { HsLitChirho::HsInt8PrimChirho($1) }
    | PRIMINTEGER16                 { HsLitChirho::HsInt16PrimChirho($1) }
    | PRIMINTEGER32                 { HsLitChirho::HsInt32PrimChirho($1) }
    | PRIMINTEGER64                 { HsLitChirho::HsInt64PrimChirho($1) }
    | PRIMWORD8                     { HsLitChirho::HsWord8PrimChirho($1) }
    | PRIMWORD16                    { HsLitChirho::HsWord16PrimChirho($1) }
    | PRIMWORD32                    { HsLitChirho::HsWord32PrimChirho($1) }
    | PRIMWORD64                    { HsLitChirho::HsWord64PrimChirho($1) }
    | PRIMCHAR                      { HsLitChirho::HsCharPrimChirho($1) }
    | PRIMSTRING                    { HsLitChirho::HsStringPrimChirho($1) }
    | PRIMFLOAT                     { HsLitChirho::HsFloatPrimChirho($1) }
    | PRIMDOUBLE                    { HsLitChirho::HsDoublePrimChirho($1) }

-- A block that layout opened ends where layout closes it, or where what follows cannot
-- belong to it: `parse-error(t)` in the Haskell Report.

close :: { () }
    : vccurly                       { }
    | error                         { p_chirho.pop_context_chirho()? }

modid :: { LChirho<ModuleNameChirho> }
    : CONID                         { placed_chirho(@1, ModuleNameChirho($1)) }
    | QCONID                        { placed_chirho(@1, ModuleNameChirho(format!("{}.{}", $1.0, $1.1).as_str().into())) }

-- Counted, not kept.

commas :: { usize }
    : commas ','                    { $1 + 1 }
    | ','                           { 1 }

bars0 :: { usize }
    : bars                          { $1 }
    |                               { 0 }

bars :: { usize }
    : bars '|'                      { $1 + 1 }
    | '|'                           { 1 }
