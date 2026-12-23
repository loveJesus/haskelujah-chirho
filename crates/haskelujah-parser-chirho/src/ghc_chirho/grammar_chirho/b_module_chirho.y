-- For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

-- Modules with their exports and imports, from GHC 9.14.1's `Parser.y`.
-- workflow: next-pipeline-chirho/front-end-chirho/parse-chirho (grammar)

identifier :: { LNameChirho }
    : qvar                          { $1 }
    | qcon                          { $1 }
    | qvarop                        { $1 }
    | qconop                        { $1 }
    | '->'                          { wired_name_chirho(@1, WiredThingChirho::FunTyConChirho) }

-- Backpack: `.bkp` files, which nothing here compiles. The productions stay, so that the
-- tables are those of GHC's whole grammar; they make no values.

backpack :: { () }
    : implicit_top units close      { }
    | '{' units '}'                 { }

units :: { () }
    : units ';' unit                { }
    | units ';'                     { }
    | unit                          { }

unit :: { () }
    : 'unit' pkgname 'where' unitbody
                                    { }

unitid :: { () }
    : pkgname                       { }
    | pkgname '[' msubsts ']'       { }

msubsts :: { () }
    : msubsts ',' msubst            { }
    | msubsts ','                   { }
    | msubst                        { }

msubst :: { () }
    : modid '=' moduleid            { }
    | modid VARSYM modid VARSYM     { }

moduleid :: { () }
    : VARSYM modid VARSYM           { }
    | unitid ':' modid              { }

pkgname :: { () }
    : STRING                        { }
    | litpkgname                    { }

litpkgname_segment :: { () }
    : VARID                         { }
    | CONID                         { }
    | special_id                    { }

HYPHEN :: { () }
    : '-'                           { }
    | PREFIX_MINUS                  { }
    | VARSYM                        { }

litpkgname :: { () }
    : litpkgname_segment            { }
    | litpkgname_segment HYPHEN litpkgname
                                    { }

mayberns :: { () }
    :                               { }
    | '(' rns ')'                   { }

rns :: { () }
    : rns ',' rn                    { }
    | rns ','                       { }
    | rn                            { }

rn :: { () }
    : modid 'as' modid              { }
    | modid                         { }

unitbody :: { () }
    : '{' unitdecls '}'             { }
    | vocurly unitdecls close       { }

unitdecls :: { () }
    : unitdecls ';' unitdecl        { }
    | unitdecls ';'                 { }
    | unitdecl                      { }

unitdecl :: { () }
    : 'module' maybe_src modid maybe_warning_pragma maybeexports 'where' body
                                    { }
    | 'signature' modid maybe_warning_pragma maybeexports 'where' body
                                    { }
    | 'dependency' unitid mayberns  { }
    | 'dependency' 'signature' unitid
                                    { }

-- The module.

signature :: { LModuleChirho }
    : 'signature' modid maybe_warning_pragma maybeexports 'where' body
        { module_chirho(p_chirho.file_span_chirho(), Some($2), $3, $4, $6) }

module :: { LModuleChirho }
    : 'module' modid maybe_warning_pragma maybeexports 'where' body
        { module_chirho(p_chirho.file_span_chirho(), Some($2), $3, $4, $6) }
    | body2
        { module_chirho(p_chirho.file_span_chirho(), None, None, None, $1) }

missing_module_keyword :: { () }
    :                               { p_chirho.push_module_context_chirho() }

implicit_top :: { () }
    :                               { p_chirho.push_module_context_chirho() }

body :: { ModuleBodyChirho }
    : '{' top '}'                   { $2 }
    | vocurly top close             { $2 }

body2 :: { ModuleBodyChirho }
    : '{' top '}'                   { $2 }
    | missing_module_keyword top close
                                    { $2 }

top :: { ModuleBodyChirho }
    : semis top1                    { $2 }

top1 :: { ModuleBodyChirho }
    : importdecls_semi topdecls_cs_semi
                                    { ($1, cv_top_decls_chirho($2)) }
    | importdecls_semi topdecls_cs  { ($1, cv_top_decls_chirho($2)) }
    | importdecls                   { ($1, Vec::new()) }

-- The header alone, for finding what a module imports.

header :: { LModuleChirho }
    : 'module' modid maybe_warning_pragma maybeexports 'where' header_body
        { module_chirho(p_chirho.file_span_chirho(), Some($2), $3, $4, ($6, Vec::new())) }
    | 'signature' modid maybe_warning_pragma maybeexports 'where' header_body
        { module_chirho(p_chirho.file_span_chirho(), Some($2), $3, $4, ($6, Vec::new())) }
    | header_body2
        { module_chirho(p_chirho.file_span_chirho(), None, None, None, ($1, Vec::new())) }

header_body :: { ImportsChirho }
    : '{' header_top                { $2 }
    | vocurly header_top            { $2 }

header_body2 :: { ImportsChirho }
    : '{' header_top                { $2 }
    | missing_module_keyword header_top
                                    { $2 }

header_top :: { ImportsChirho }
    : semis header_top_importdecls  { $2 }

header_top_importdecls :: { ImportsChirho }
    : importdecls_semi              { $1 }
    | importdecls                   { $1 }

-- Exports.

maybeexports :: { Option<LImpExpsChirho> }
    : '(' exportlist ')'            { Some(placed_chirho(@$, $2)) }
    |                               { None }

exportlist :: { Vec<LIEChirho<PsChirho>> }
    : exportlist1                   { $1 }
    |                               { Vec::new() }
    | exportlist1 ','               { $1 }
    | ','                           { Vec::new() }

exportlist1 :: { Vec<LIEChirho<PsChirho>> }
    : exportlist1 ',' export_cs     { push_chirho($1, $3) }
    | export_cs                     { vec![$1] }

export_cs :: { LIEChirho<PsChirho> }
    : export                        { $1 }

export :: { LIEChirho<PsChirho> }
    : maybe_warning_pragma qcname_ext export_subspec
        { placed_chirho(@$, import_export_chirho(p_chirho, $1, $2, $3)?) }
    | maybe_warning_pragma 'module' modid
        { placed_chirho(@$, IEChirho::IEModuleContentsChirho($1, $3)) }
    | maybe_warning_pragma 'pattern' qcon
        { placed_chirho(@$, IEChirho::IEVarChirho(
            $1,
            placed_chirho(cover_chirho(@2, @3), IEWrappedNameChirho::IEPatternChirho($3)),
        )) }
    | maybe_warning_pragma 'default' qtycon
        { placed_chirho(@$, IEChirho::IEThingAbsChirho(
            $1,
            placed_chirho(cover_chirho(@2, @3), IEWrappedNameChirho::IEDefaultChirho($3)),
        )) }

export_subspec :: { SubSpecChirho }
    :                               { SubSpecChirho::AbsentChirho }
    | '(' qcnames ')'               { sub_spec_chirho($2) }

qcnames :: { Vec<LChirho<SubItemChirho>> }
    :                               { Vec::new() }
    | qcnames1                      { $1 }

qcnames1 :: { Vec<LChirho<SubItemChirho>> }
    : qcnames1 ',' qcname_ext_w_wildcard
                                    { push_chirho($1, $3) }
    | qcname_ext_w_wildcard         { vec![$1] }

qcname_ext_w_wildcard :: { LChirho<SubItemChirho> }
    : qcname_ext                    { $1.map_chirho(SubItemChirho::NameChirho) }
    | '..'                          { placed_chirho(@1, SubItemChirho::WildcardChirho) }

qcname_ext :: { LIEWrappedNameChirho<PsChirho> }
    : qcname                        { placed_chirho(@$, IEWrappedNameChirho::IENameChirho($1)) }
    | 'type' oqtycon                { placed_chirho(@$, type_item_chirho(p_chirho, @1, $2)) }
    | 'data' qvarcon                { placed_chirho(@$, data_item_chirho(p_chirho, @1, $2)) }

qcname :: { LNameChirho }
    : qvar                          { $1 }
    | oqtycon_no_varcon             { $1 }

-- Imports. A semicolon stands between two items, and any number of them is allowed.

semis1 :: { () }
    : semis1 ';'                    { }
    | ';'                           { }

semis :: { () }
    : semis ';'                     { }
    |                               { }

importdecls :: { ImportsChirho }
    : importdecls_semi importdecl   { push_chirho($1, $2) }

importdecls_semi :: { ImportsChirho }
    : importdecls_semi importdecl semis1
                                    { push_chirho($1, $2) }
    |                               { Vec::new() }

importdecl :: { LImportDeclChirho<PsChirho> }
    : 'import' maybe_src maybe_splice maybe_safe optqualified maybe_pkg modid maybe_splice optqualified maybeas maybeimpspec
        {
            let qualified_chirho = import_qualified_chirho(p_chirho, $5, $9);
            let level_chirho = import_level_chirho(p_chirho, $3, $8);
            placed_chirho(@$, ImportDeclChirho {
                implicit_chirho: false,
                name_chirho: $7,
                package_chirho: $6,
                source_chirho: $2,
                level_chirho,
                safe_chirho: $4,
                qualified_chirho,
                as_chirho: $10,
                list_chirho: $11,
            })
        }

maybe_src :: { IsBootChirho }
    : '{-# SOURCE' '#-}'            { IsBootChirho::IsBootChirho }
    |                               { IsBootChirho::NotBootChirho }

maybe_safe :: { bool }
    : 'safe'                        { true }
    |                               { false }

maybe_splice :: { Option<LChirho<ImportLevelChirho>> }
    : 'splice'                      { Some(placed_chirho(@1, ImportLevelChirho::SpliceLevelChirho)) }
    | 'quote'                       { Some(placed_chirho(@1, ImportLevelChirho::QuoteLevelChirho)) }
    |                               { None }

maybe_pkg :: { Option<SymbolChirho> }
    : STRING
        {
            let package_chirho = $1.symbol_chirho();
            if !looks_like_package_name_chirho(&package_chirho) {
                p_chirho.error_chirho(@1, PsErrorChirho::PsErrInvalidPackageNameChirho);
            }
            Some(package_chirho)
        }
    |                               { None }

optqualified :: { Option<SpanChirho> }
    : 'qualified'                   { Some(@1) }
    |                               { None }

maybeas :: { Option<LChirho<ModuleNameChirho>> }
    : 'as' modid                    { Some($2) }
    |                               { None }

maybeimpspec :: { Option<(ImportListChirho, LImpExpsChirho)> }
    : impspec                       { check_import_spec_chirho(p_chirho, &$1.1.node_chirho)?; Some($1) }
    |                               { None }

impspec :: { (ImportListChirho, LImpExpsChirho) }
    : '(' importlist ')'            { (ImportListChirho::ExactlyChirho, placed_chirho(@$, $2)) }
    | 'hiding' '(' importlist ')'   { (ImportListChirho::EverythingButChirho, placed_chirho(@$, $3)) }

importlist :: { Vec<LIEChirho<PsChirho>> }
    : importlist1                   { $1 }
    |                               { Vec::new() }
    | importlist1 ','               { $1 }
    | ','                           { Vec::new() }

importlist1 :: { Vec<LIEChirho<PsChirho>> }
    : importlist1 ',' import        { push_chirho($1, $3) }
    | import                        { vec![$1] }

import :: { LIEChirho<PsChirho> }
    : qcname_ext export_subspec
        { placed_chirho(@$, import_export_chirho(p_chirho, None, $1, $2)?) }
    | 'module' modid
        { placed_chirho(@$, IEChirho::IEModuleContentsChirho(None, $2)) }
    | 'pattern' qcon
        { placed_chirho(@$, IEChirho::IEVarChirho(
            None,
            placed_chirho(@$, IEWrappedNameChirho::IEPatternChirho($2)),
        )) }

-- Fixity declarations.

prec :: { Option<LChirho<i32>> }
    :                               { None }
    | INTEGER                       { Some(placed_chirho(@1, small_number_chirho(&$1.value_chirho))) }

infix :: { FixityDirectionChirho }
    : 'infix'                       { FixityDirectionChirho::InfixNChirho }
    | 'infixl'                      { FixityDirectionChirho::InfixLChirho }
    | 'infixr'                      { FixityDirectionChirho::InfixRChirho }

ops :: { Vec<LNameChirho> }
    : ops ',' op                    { push_chirho($1, $3) }
    | op                            { vec![$1] }
