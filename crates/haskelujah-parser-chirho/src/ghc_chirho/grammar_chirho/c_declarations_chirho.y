-- For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

-- Declarations: classes, types, instances and what stands in their bodies, rules,
-- warnings, annotations and foreign declarations, from GHC 9.14.1's `Parser.y`.
-- workflow: next-pipeline-chirho/front-end-chirho/parse-chirho (grammar)

topdecls :: { Vec<LDeclChirho> }
    : topdecls_semi topdecl         { push_chirho($1, $2) }

topdecls_semi :: { Vec<LDeclChirho> }
    : topdecls_semi topdecl semis1  { push_chirho($1, $2) }
    |                               { Vec::new() }

topdecls_cs :: { Vec<LDeclChirho> }
    : topdecls_cs_semi topdecl_cs   { push_chirho($1, $2) }

topdecls_cs_semi :: { Vec<LDeclChirho> }
    : topdecls_cs_semi topdecl_cs semis1
                                    { push_chirho($1, $2) }
    |                               { Vec::new() }

topdecl_cs :: { LDeclChirho }
    : topdecl                       { $1 }

topdecl :: { LDeclChirho }
    : cl_decl                       { placed_chirho(@$, HsDeclChirho::TyClDChirho(Box::new($1))) }
    | ty_decl                       { placed_chirho(@$, HsDeclChirho::TyClDChirho(Box::new($1))) }
    | standalone_kind_sig           { placed_chirho(@$, $1) }
    | inst_decl                     { $1.map_chirho(|instance_chirho| HsDeclChirho::InstDChirho(Box::new(instance_chirho))) }
    | stand_alone_deriving          { placed_chirho(@$, HsDeclChirho::DerivDChirho($1)) }
    | role_annot                    { placed_chirho(@$, $1) }
    | default_decl                  { placed_chirho(@$, HsDeclChirho::DefDChirho($1)) }
    | 'foreign' fdecl               { placed_chirho(@$, HsDeclChirho::ForDChirho($2)) }
    | '{-# DEPRECATED' deprecations '#-}'
                                    { placed_chirho(@$, HsDeclChirho::WarningDChirho($2)) }
    | '{-# WARNING' warnings '#-}'  { placed_chirho(@$, HsDeclChirho::WarningDChirho($2)) }
    | '{-# RULES' rules '#-}'       { placed_chirho(@$, HsDeclChirho::RuleDChirho($2)) }
    | annotation                    { placed_chirho(@$, HsDeclChirho::AnnDChirho($1)) }
    | decl_no_th                    { $1 }
    | infixexp                      { splice_decl_chirho(expression_chirho(p_chirho, $1)?) }

-- Classes.

cl_decl :: { TyClDeclChirho<PsChirho> }
    : 'class' tycl_hdr fds where_cls
                                    { class_decl_chirho(p_chirho, $2, $3, $4)? }

default_decl :: { DefaultDeclChirho<PsChirho> }
    : 'default' opt_class '(' comma_types0 ')'
        { DefaultDeclChirho { class_chirho: $2, types_chirho: $4.into() } }

-- Type synonyms, data types and families.

ty_decl :: { TyClDeclChirho<PsChirho> }
    : 'type' type '=' ktype         { synonym_chirho(p_chirho, $2, $4)? }
    | 'type' 'family' type opt_tyfam_kind_sig opt_injective_info where_type_family
        { family_decl_chirho(p_chirho, $6, TopLevelFlagChirho::TopLevelChirho, $3, ($4, $5))? }
    | type_data_or_newtype capi_ctype tycl_hdr constrs maybe_derivings
        { data_decl_chirho(p_chirho, @$, $1, $2, $3, DataBodyChirho {
            kind_chirho: None,
            constructors_chirho: $4,
            deriving_chirho: $5,
        })? }
    | type_data_or_newtype capi_ctype tycl_hdr opt_kind_sig gadt_constrlist maybe_derivings
        { data_decl_chirho(p_chirho, @$, $1, $2, $3, DataBodyChirho {
            kind_chirho: $4,
            constructors_chirho: $5,
            deriving_chirho: $6,
        })? }
    | 'data' 'family' type opt_datafam_kind_sig
        { family_decl_chirho(
            p_chirho,
            FamilyInfoChirho::DataFamilyChirho,
            TopLevelFlagChirho::TopLevelChirho,
            $3,
            ($4, None),
        )? }

standalone_kind_sig :: { HsDeclChirho<PsChirho> }
    : 'type' sks_vars '::' sigktype { kind_signature_chirho(p_chirho, $2, $4)? }

sks_vars :: { LChirho<Vec<LNameChirho>> }
    : sks_vars ',' oqtycon          { placed_chirho(@$, push_chirho($1.node_chirho, $3)) }
    | oqtycon                       { placed_chirho(@$, vec![$1]) }

inst_decl :: { LChirho<InstDeclChirho<PsChirho>> }
    : 'instance' maybe_warning_pragma overlap_pragma inst_type where_inst
        {
            let body_chirho = cv_binds_and_sigs_chirho(p_chirho, $5);
            placed_chirho(@$, InstDeclChirho::ClsInstDChirho(ClsInstDeclChirho {
                warning_chirho: $2,
                type_chirho: $4,
                binds_chirho: body_chirho.binds_chirho,
                signatures_chirho: class_op_sigs_chirho(body_chirho.signatures_chirho),
                type_families_chirho: body_chirho.type_instances_chirho,
                data_families_chirho: body_chirho.data_instances_chirho,
                overlap_chirho: $3,
            }))
        }
    | 'type' 'instance' ty_fam_inst_eqn
        { placed_chirho(@$, InstDeclChirho::TyFamInstDChirho($3.node_chirho)) }
    | data_or_newtype 'instance' capi_ctype datafam_inst_hdr constrs maybe_derivings
        { data_instance_chirho(p_chirho, @$, $1, $3, $4, DataBodyChirho {
            kind_chirho: None,
            constructors_chirho: $5,
            deriving_chirho: $6,
        })? }
    | data_or_newtype 'instance' capi_ctype datafam_inst_hdr opt_kind_sig gadt_constrlist maybe_derivings
        { data_instance_chirho(p_chirho, gadt_instance_place_chirho([@1, @4, @6, @7]), $1, $3, $4, DataBodyChirho {
            kind_chirho: $5,
            constructors_chirho: $6,
            deriving_chirho: $7,
        })? }

overlap_pragma :: { Option<LChirho<OverlapModeChirho>> }
    : '{-# OVERLAPPABLE' '#-}'      { Some(placed_chirho(@$, OverlapModeChirho::OverlappableChirho)) }
    | '{-# OVERLAPPING' '#-}'       { Some(placed_chirho(@$, OverlapModeChirho::OverlappingChirho)) }
    | '{-# OVERLAPS' '#-}'          { Some(placed_chirho(@$, OverlapModeChirho::OverlapsChirho)) }
    | '{-# INCOHERENT' '#-}'        { Some(placed_chirho(@$, OverlapModeChirho::IncoherentChirho)) }
    |                               { None }

deriv_strategy_no_via :: { LDerivStrategyChirho<PsChirho> }
    : 'stock'                       { placed_chirho(@$, DerivStrategyChirho::StockStrategyChirho) }
    | 'anyclass'                    { placed_chirho(@$, DerivStrategyChirho::AnyclassStrategyChirho) }
    | 'newtype'                     { placed_chirho(@$, DerivStrategyChirho::NewtypeStrategyChirho) }

deriv_strategy_via :: { LDerivStrategyChirho<PsChirho> }
    : 'via' sigktype                { placed_chirho(@$, DerivStrategyChirho::ViaStrategyChirho($2)) }

deriv_standalone_strategy :: { Option<LDerivStrategyChirho<PsChirho>> }
    : 'stock'                       { Some(placed_chirho(@$, DerivStrategyChirho::StockStrategyChirho)) }
    | 'anyclass'                    { Some(placed_chirho(@$, DerivStrategyChirho::AnyclassStrategyChirho)) }
    | 'newtype'                     { Some(placed_chirho(@$, DerivStrategyChirho::NewtypeStrategyChirho)) }
    | deriv_strategy_via            { Some($1) }
    |                               { None }

opt_class :: { Option<LNameChirho> }
    :                               { None }
    | qtycon                        { Some($1) }

-- Families.

opt_injective_info :: { Option<LChirho<InjectivityAnnChirho<PsChirho>>> }
    :                               { None }
    | '|' injectivity_cond          { Some($2) }

injectivity_cond :: { LChirho<InjectivityAnnChirho<PsChirho>> }
    : tyvarid '->' inj_varids
        { placed_chirho(@$, InjectivityAnnChirho { result_chirho: $1, determined_chirho: $3 }) }

inj_varids :: { Vec<LNameChirho> }
    : inj_varids tyvarid            { push_chirho($1, $2) }
    | tyvarid                       { vec![$1] }

where_type_family :: { FamilyInfoChirho<PsChirho> }
    :                               { FamilyInfoChirho::OpenTypeFamilyChirho }
    | 'where' ty_fam_inst_eqn_list  { FamilyInfoChirho::ClosedTypeFamilyChirho($2) }

ty_fam_inst_eqn_list :: { Option<Vec<LTyFamInstDeclChirho<PsChirho>>> }
    : '{' ty_fam_inst_eqns '}'      { Some($2) }
    | vocurly ty_fam_inst_eqns close
                                    { Some($2) }
    | '{' '..' '}'                  { None }
    | vocurly '..' close            { None }

ty_fam_inst_eqns :: { Vec<LTyFamInstDeclChirho<PsChirho>> }
    : ty_fam_inst_eqns ';' ty_fam_inst_eqn
                                    { push_chirho($1, $3) }
    | ty_fam_inst_eqns ';'          { $1 }
    | ty_fam_inst_eqn               { vec![$1] }
    |                               { Vec::new() }

ty_fam_inst_eqn :: { LTyFamInstDeclChirho<PsChirho> }
    : 'forall' tv_bndrs '.' type '=' ktype
        {
            hint_explicit_forall_chirho(p_chirho, @1);
            let binders_chirho = plain_binders_chirho(p_chirho, $2.into())?;
            let binders_chirho = HsOuterTyVarBndrsChirho::HsOuterExplicitChirho(binders_chirho);
            placed_chirho(@$, family_equation_chirho(p_chirho, binders_chirho, $4, $6)?)
        }
    | type '=' ktype
        {
            let binders_chirho = HsOuterTyVarBndrsChirho::HsOuterImplicitChirho(());
            placed_chirho(@$, family_equation_chirho(p_chirho, binders_chirho, $1, $3)?)
        }

-- What a class says of its families: a family or a default for one.

at_decl_cls :: { LDeclChirho }
    : 'data' opt_family type opt_datafam_kind_sig
        { placed_chirho(@$, associated_family_chirho(
            p_chirho,
            FamilyInfoChirho::DataFamilyChirho,
            $3,
            ($4, None),
        )?) }
    | 'type' type opt_at_kind_inj_sig
        { placed_chirho(@$, associated_family_chirho(
            p_chirho,
            FamilyInfoChirho::OpenTypeFamilyChirho,
            $2,
            $3,
        )?) }
    | 'type' 'family' type opt_at_kind_inj_sig
        { placed_chirho(@$, associated_family_chirho(
            p_chirho,
            FamilyInfoChirho::OpenTypeFamilyChirho,
            $3,
            $4,
        )?) }
    | 'type' ty_fam_inst_eqn
        { placed_chirho(@$, type_instance_chirho($2)) }
    | 'type' 'instance' ty_fam_inst_eqn
        { placed_chirho(@$, type_instance_chirho($3)) }

opt_family :: { () }
    :                               { }
    | 'family'                      { }

opt_instance :: { () }
    :                               { }
    | 'instance'                    { }

at_decl_inst :: { LChirho<InstDeclChirho<PsChirho>> }
    : 'type' opt_instance ty_fam_inst_eqn
        { placed_chirho(@$, InstDeclChirho::TyFamInstDChirho($3.node_chirho)) }
    | data_or_newtype opt_instance capi_ctype datafam_inst_hdr constrs maybe_derivings
        { data_instance_chirho(p_chirho, @$, $1, $3, $4, DataBodyChirho {
            kind_chirho: None,
            constructors_chirho: $5,
            deriving_chirho: $6,
        })? }
    | data_or_newtype opt_instance capi_ctype datafam_inst_hdr opt_kind_sig gadt_constrlist maybe_derivings
        { data_instance_chirho(p_chirho, gadt_instance_place_chirho([@1, @4, @6, @7]), $1, $3, $4, DataBodyChirho {
            kind_chirho: $5,
            constructors_chirho: $6,
            deriving_chirho: $7,
        })? }

type_data_or_newtype :: { DataKindChirho }
    : 'data'
        { DataKindChirho { new_or_data_chirho: NewOrDataChirho::DataTypeChirho, is_type_data_chirho: false } }
    | 'newtype'
        { DataKindChirho { new_or_data_chirho: NewOrDataChirho::NewTypeChirho, is_type_data_chirho: false } }
    | 'type' 'data'
        { DataKindChirho { new_or_data_chirho: NewOrDataChirho::DataTypeChirho, is_type_data_chirho: true } }

data_or_newtype :: { NewOrDataChirho }
    : 'data'                        { NewOrDataChirho::DataTypeChirho }
    | 'newtype'                     { NewOrDataChirho::NewTypeChirho }

opt_kind_sig :: { Option<LTypeChirho> }
    :                               { None }
    | '::' kind                     { Some($2) }

opt_datafam_kind_sig :: { LChirho<FamilyResultSigChirho<PsChirho>> }
    :                               { LChirho::no_place_chirho(FamilyResultSigChirho::NoSigChirho) }
    | '::' kind                     { placed_chirho(@$, FamilyResultSigChirho::KindSigChirho($2)) }

opt_tyfam_kind_sig :: { LChirho<FamilyResultSigChirho<PsChirho>> }
    :                               { LChirho::no_place_chirho(FamilyResultSigChirho::NoSigChirho) }
    | '::' kind                     { placed_chirho(@$, FamilyResultSigChirho::KindSigChirho($2)) }
    | '=' tv_bndr
        { placed_chirho(@$, FamilyResultSigChirho::TyVarSigChirho(plain_binder_chirho(p_chirho, $2)?)) }

opt_at_kind_inj_sig :: { FamilyResultChirho }
    :                               { (LChirho::no_place_chirho(FamilyResultSigChirho::NoSigChirho), None) }
    | '::' kind                     { (placed_chirho(@2, FamilyResultSigChirho::KindSigChirho($2)), None) }
    | '=' tv_bndr_no_braces '|' injectivity_cond
        {
            let binder_chirho = plain_binder_chirho(p_chirho, $2)?;
            let result_chirho = FamilyResultSigChirho::TyVarSigChirho(binder_chirho);
            (placed_chirho(cover_chirho(@1, @2), result_chirho), Some($4))
        }

-- The heads of declarations.

tycl_hdr :: { ContextAndHeadChirho }
    : context '=>' type             { (Some($1), $3) }
    | type                          { (None, $1) }

datafam_inst_hdr :: { (FamilyBindersChirho, ContextAndHeadChirho) }
    : 'forall' tv_bndrs '.' context '=>' type
        {
            hint_explicit_forall_chirho(p_chirho, @1);
            let binders_chirho = plain_binders_chirho(p_chirho, $2.into())?;
            (HsOuterTyVarBndrsChirho::HsOuterExplicitChirho(binders_chirho), (Some($4), $6))
        }
    | 'forall' tv_bndrs '.' type
        {
            hint_explicit_forall_chirho(p_chirho, @1);
            let binders_chirho = plain_binders_chirho(p_chirho, $2.into())?;
            (HsOuterTyVarBndrsChirho::HsOuterExplicitChirho(binders_chirho), (None, $4))
        }
    | context '=>' type
        { (HsOuterTyVarBndrsChirho::HsOuterImplicitChirho(()), (Some($1), $3)) }
    | type
        { (HsOuterTyVarBndrsChirho::HsOuterImplicitChirho(()), (None, $1)) }

capi_ctype :: { Option<LChirho<CTypeChirho>> }
    : '{-# CTYPE' STRING STRING '#-}'
        { Some(placed_chirho(@$, CTypeChirho { header_chirho: Some($2), name_chirho: $3 })) }
    | '{-# CTYPE' STRING '#-}'
        { Some(placed_chirho(@$, CTypeChirho { header_chirho: None, name_chirho: $2 })) }
    |                               { None }

-- Deriving on its own.

stand_alone_deriving :: { DerivDeclChirho<PsChirho> }
    : 'deriving' deriv_standalone_strategy 'instance' maybe_warning_pragma overlap_pragma inst_type
        { DerivDeclChirho {
            warning_chirho: $4,
            type_chirho: HsWildCardBndrsChirho { ext_chirho: (), body_chirho: $6 },
            strategy_chirho: $2,
            overlap_chirho: $5,
        } }

-- Roles.

role_annot :: { HsDeclChirho<PsChirho> }
    : 'type' 'role' oqtycon maybe_roles
                                    { role_annotation_chirho(p_chirho, $3, $4)? }

maybe_roles :: { Vec<LChirho<Option<SymbolChirho>>> }
    :                               { Vec::new() }
    | roles                         { $1 }

roles :: { Vec<LChirho<Option<SymbolChirho>>> }
    : role                          { vec![$1] }
    | roles role                    { push_chirho($1, $2) }

role :: { LChirho<Option<SymbolChirho>> }
    : VARID                         { placed_chirho(@1, Some($1)) }
    | '_'                           { placed_chirho(@1, None) }

-- Pattern synonyms.

pattern_synonym_decl :: { LDeclChirho }
    : 'pattern' pattern_synonym_lhs '=' pat_syn_pat
        { placed_chirho(@$, pattern_synonym_chirho($2, $4, HsPatSynDirChirho::ImplicitBidirectionalChirho)) }
    | 'pattern' pattern_synonym_lhs '<-' pat_syn_pat
        { placed_chirho(@$, pattern_synonym_chirho($2, $4, HsPatSynDirChirho::UnidirectionalChirho)) }
    | 'pattern' pattern_synonym_lhs '<-' pat_syn_pat where_decls
        {
            let matches_chirho = pattern_synonym_matches_chirho(p_chirho, $2.0, $5)?;
            let direction_chirho = HsPatSynDirChirho::ExplicitBidirectionalChirho(matches_chirho);
            placed_chirho(@$, pattern_synonym_chirho($2, $4, direction_chirho))
        }

pattern_synonym_lhs :: { (LNameChirho, HsPatSynDetailsChirho<PsChirho>) }
    : con vars0                     { ($1, HsConDetailsChirho::PrefixConChirho($2.into())) }
    | varid conop varid             { ($2, HsConDetailsChirho::InfixConChirho($1, $3)) }
    | con '{' cvars1 '}'            { ($1, HsConDetailsChirho::RecConChirho($3.into())) }

vars0 :: { VecDeque<LNameChirho> }
    :                               { VecDeque::new() }
    | varid vars0                   { front_chirho($1, $2) }

cvars1 :: { VecDeque<RecordPatSynFieldChirho<PsChirho>> }
    : var                           { VecDeque::from([pattern_synonym_field_chirho($1)]) }
    | var ',' cvars1                { front_chirho(pattern_synonym_field_chirho($1), $3) }

where_decls :: { LChirho<Vec<LDeclChirho>> }
    : 'where' '{' decls '}'         { placed_chirho(@$, $3) }
    | 'where' vocurly decls close   { placed_chirho(@$, $3) }

pattern_synonym_sig :: { SigChirho<PsChirho> }
    : 'pattern' con_list '::' sigtype
                                    { SigChirho::PatSynSigChirho($2.into(), $4) }

qvarcon :: { LNameChirho }
    : qvar                          { $1 }
    | qcon                          { $1 }

-- Blocks of declarations: in a class, in an instance, and elsewhere.

decl_cls :: { LDeclChirho }
    : at_decl_cls                   { $1 }
    | decl                          { $1 }
    | 'default' infixexp '::' sigtype
        {
            let method_chirho = expression_chirho(p_chirho, $2)?;
            let method_chirho = check_val_sig_lhs_chirho(p_chirho, &method_chirho)?;
            placed_chirho(@$, HsDeclChirho::SigDChirho(SigChirho::ClassOpSigChirho {
                is_default_chirho: true,
                names_chirho: vec![method_chirho],
                type_chirho: $4,
            }))
        }

decls_cls :: { Vec<LDeclChirho> }
    : decls_cls ';' decl_cls        { push_chirho($1, $3) }
    | decls_cls ';'                 { $1 }
    | decl_cls                      { vec![$1] }
    |                               { Vec::new() }

decllist_cls :: { Vec<LDeclChirho> }
    : '{' decls_cls '}'             { $2 }
    | vocurly decls_cls close       { $2 }

where_cls :: { Vec<LDeclChirho> }
    : 'where' decllist_cls          { $2 }
    |                               { Vec::new() }

decl_inst :: { LDeclChirho }
    : at_decl_inst                  { $1.map_chirho(|instance_chirho| HsDeclChirho::InstDChirho(Box::new(instance_chirho))) }
    | decl                          { $1 }

decls_inst :: { Vec<LDeclChirho> }
    : decls_inst ';' decl_inst      { push_chirho($1, $3) }
    | decls_inst ';'                { $1 }
    | decl_inst                     { vec![$1] }
    |                               { Vec::new() }

decllist_inst :: { Vec<LDeclChirho> }
    : '{' decls_inst '}'            { $2 }
    | vocurly decls_inst close      { $2 }

where_inst :: { Vec<LDeclChirho> }
    : 'where' decllist_inst         { $2 }
    |                               { Vec::new() }

decls :: { Vec<LDeclChirho> }
    : decls ';' decl                { push_chirho($1, $3) }
    | decls ';'                     { $1 }
    | decl                          { vec![$1] }
    |                               { Vec::new() }

decllist :: { Vec<LDeclChirho> }
    : '{' decls '}'                 { $2 }
    | vocurly decls close           { $2 }

binds :: { LocalsChirho }
    : decllist                      { cv_bind_group_chirho(p_chirho, $1) }
    | '{' dbinds '}'                { HsLocalBindsChirho::HsIPBindsChirho($2) }
    | vocurly dbinds close          { HsLocalBindsChirho::HsIPBindsChirho($2) }

wherebinds :: { LocalsChirho }
    : 'where' binds                 { $2 }
    |                               { HsLocalBindsChirho::EmptyLocalBindsChirho }

-- Rewrite rules.

rules :: { Vec<LChirho<RuleDeclChirho<PsChirho>>> }
    : rules ';' rule                { push_chirho($1, $3) }
    | rules ';'                     { $1 }
    | rule                          { vec![$1] }
    |                               { Vec::new() }

rule :: { LChirho<RuleDeclChirho<PsChirho>> }
    : STRING rule_activation rule_foralls infixexp '=' exp
        {
            let lhs_chirho = expression_chirho(p_chirho, $4)?;
            let rhs_chirho = expression_chirho(p_chirho, $6)?;
            placed_chirho(@$, RuleDeclChirho {
                ext_chirho: (),
                name_chirho: placed_chirho(@1, $1),
                activation_chirho: $2.unwrap_or(ActivationChirho::AlwaysActiveChirho),
                binders_chirho: $3.unwrap_or_else(|| rule_binders_chirho(None, Vec::new())),
                lhs_chirho,
                rhs_chirho,
            })
        }

rule_activation :: { Option<ActivationChirho> }
    : %shift                        { None }
    | rule_explicit_activation      { Some($1) }

rule_activation_marker :: { () }
    : PREFIX_TILDE                  { }
    | VARSYM
        {
            if &*$1 != "~" {
                p_chirho.error_chirho(@1, PsErrorChirho::PsErrInvalidRuleActivationMarkerChirho);
            }
        }

rule_explicit_activation :: { ActivationChirho }
    : '[' INTEGER ']'
        { ActivationChirho::ActiveAfterChirho(phase_chirho(&$2.value_chirho)) }
    | '[' rule_activation_marker INTEGER ']'
        { ActivationChirho::ActiveBeforeChirho(phase_chirho(&$3.value_chirho)) }
    | '[' rule_activation_marker ']'
        { ActivationChirho::NeverActiveChirho }

rule_foralls :: { Option<RuleBndrsChirho<PsChirho>> }
    : 'forall' rule_vars '.' 'forall' rule_vars '.'
        {
            hint_explicit_forall_chirho(p_chirho, @1);
            let type_vars_chirho = Vec::from($2);
            check_rule_type_vars_chirho(p_chirho, &type_vars_chirho)?;
            Some(rule_binders_chirho(Some(type_vars_chirho), $5.into()))
        }
    | 'forall' rule_vars '.'        { Some(rule_binders_chirho(None, $2.into())) }
    | %shift                        { None }

rule_vars :: { VecDeque<LRuleVarChirho> }
    : rule_var rule_vars            { front_chirho($1, $2) }
    |                               { VecDeque::new() }

rule_var :: { LRuleVarChirho }
    : varid                         { placed_chirho(@$, ($1, None)) }
    | '(' varid '::' ctype ')'      { placed_chirho(@$, ($2, Some($4))) }

-- Warnings and annotations.

maybe_warning_pragma :: { Option<LChirho<WarningTxtChirho>> }
    : '{-# DEPRECATED' strings '#-}'
        { Some(placed_chirho(@$, WarningTxtChirho::DeprecatedTxtChirho($2))) }
    | '{-# WARNING' warning_category strings '#-}'
        { Some(placed_chirho(@$, WarningTxtChirho::WarningTxtChirho { category_chirho: $2, lines_chirho: $3 })) }
    |                               { None }

warning_category :: { Option<SymbolChirho> }
    : 'in' STRING                   { Some($2.symbol_chirho()) }
    |                               { None }

warnings :: { Vec<LChirho<WarnDeclChirho<PsChirho>>> }
    : warnings ';' warning          { push_chirho($1, $3) }
    | warnings ';'                  { $1 }
    | warning                       { vec![$1] }
    |                               { Vec::new() }

warning :: { LChirho<WarnDeclChirho<PsChirho>> }
    : warning_category namespace_spec namelist strings
        { placed_chirho(@$, WarnDeclChirho {
            namespace_chirho: $2,
            names_chirho: $3.into(),
            text_chirho: WarningTxtChirho::WarningTxtChirho { category_chirho: $1, lines_chirho: $4 },
        }) }

namespace_spec :: { NamespaceSpecifierChirho }
    : 'type'                        { NamespaceSpecifierChirho::TypeNamespaceSpecifierChirho }
    | 'data'                        { NamespaceSpecifierChirho::DataNamespaceSpecifierChirho }
    |                               { NamespaceSpecifierChirho::NoNamespaceSpecifierChirho }

deprecations :: { Vec<LChirho<WarnDeclChirho<PsChirho>>> }
    : deprecations ';' deprecation  { push_chirho($1, $3) }
    | deprecations ';'              { $1 }
    | deprecation                   { vec![$1] }
    |                               { Vec::new() }

deprecation :: { LChirho<WarnDeclChirho<PsChirho>> }
    : namespace_spec namelist strings
        { placed_chirho(@$, WarnDeclChirho {
            namespace_chirho: $1,
            names_chirho: $2.into(),
            text_chirho: WarningTxtChirho::DeprecatedTxtChirho($3),
        }) }

strings :: { Vec<HsTextChirho> }
    : STRING                        { vec![$1] }
    | '[' stringlist ']'            { $2 }

stringlist :: { Vec<HsTextChirho> }
    : stringlist ',' STRING         { push_chirho($1, $3) }
    | STRING                        { vec![$1] }
    |                               { Vec::new() }

annotation :: { AnnDeclChirho<PsChirho> }
    : '{-# ANN' name_var aexp '#-}'
        { AnnDeclChirho {
            provenance_chirho: AnnProvenanceChirho::ValueAnnProvenanceChirho($2),
            value_chirho: expression_chirho(p_chirho, $3)?,
        } }
    | '{-# ANN' 'type' otycon aexp '#-}'
        { AnnDeclChirho {
            provenance_chirho: AnnProvenanceChirho::TypeAnnProvenanceChirho($3),
            value_chirho: expression_chirho(p_chirho, $4)?,
        } }
    | '{-# ANN' 'module' aexp '#-}'
        { AnnDeclChirho {
            provenance_chirho: AnnProvenanceChirho::ModuleAnnProvenanceChirho,
            value_chirho: expression_chirho(p_chirho, $3)?,
        } }

-- Foreign declarations.

fdecl :: { ForeignDeclChirho<PsChirho> }
    : 'import' callconv safety fspec
        { foreign_import_chirho(p_chirho, $2, $3, $4)? }
    | 'import' callconv fspec
        { foreign_import_chirho(
            p_chirho,
            $2,
            LChirho::no_place_chirho(SafetyChirho::PlaySafeChirho),
            $3,
        )? }
    | 'export' callconv fspec       { foreign_export_chirho($2, $3) }

callconv :: { LChirho<CCallConvChirho> }
    : 'stdcall'                     { placed_chirho(@1, CCallConvChirho::StdCallChirho) }
    | 'ccall'                       { placed_chirho(@1, CCallConvChirho::CCallChirho) }
    | 'capi'                        { placed_chirho(@1, CCallConvChirho::CApiChirho) }
    | 'prim'                        { placed_chirho(@1, CCallConvChirho::PrimCallChirho) }
    | 'javascript'                  { placed_chirho(@1, CCallConvChirho::JavaScriptCallChirho) }

safety :: { LChirho<SafetyChirho> }
    : 'unsafe'                      { placed_chirho(@1, SafetyChirho::PlayRiskyChirho) }
    | 'safe'                        { placed_chirho(@1, SafetyChirho::PlaySafeChirho) }
    | 'interruptible'               { placed_chirho(@1, SafetyChirho::PlayInterruptibleChirho) }

fspec :: { ForeignSpecChirho }
    : STRING var '::' sigtype       { (placed_chirho(@1, $1), $2, $4) }
    | STRING_MULTI var '::' sigtype { (placed_chirho(@1, $1), $2, $4) }
    | var '::' sigtype              { (LChirho::no_place_chirho("".into()), $1, $3) }

-- Signatures.

opt_sig :: { Option<LTypeChirho> }
    :                               { None }
    | '::' ctype                    { Some($2) }

opt_tyconsig :: { Option<LNameChirho> }
    :                               { None }
    | '::' gtycon                   { Some($2) }

sigktype :: { LSigTypeChirho }
    : sigtype                       { $1 }
    | ctype '::' kind
        { LChirho::boxed_chirho(@$, HsSigTypeChirho {
            binders_chirho: HsOuterTyVarBndrsChirho::HsOuterImplicitChirho(()),
            body_chirho: LChirho::boxed_chirho(@$, HsTypeChirho::HsKindSigChirho($1, $3)),
        }) }

sigtype :: { LSigTypeChirho }
    : ctype                         { sig_type_chirho($1) }

sig_vars :: { Vec<LNameChirho> }
    : sig_vars ',' var              { push_chirho($1, $3) }
    | var                           { vec![$1] }

sigtypes1 :: { VecDeque<LSigTypeChirho> }
    : sigtype                       { VecDeque::from([$1]) }
    | sigtype ',' sigtypes1         { front_chirho($1, $3) }
