-- For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

-- Types, type variables, and the constructors and deriving clauses of data types, from
-- GHC 9.14.1's `Parser.y`.
-- workflow: next-pipeline-chirho/front-end-chirho/parse-chirho (grammar)

unpackedness :: { LChirho<SrcUnpackednessChirho> }
    : '{-# UNPACK' '#-}'            { placed_chirho(@$, SrcUnpackednessChirho::SrcUnpackChirho) }
    | '{-# NOUNPACK' '#-}'          { placed_chirho(@$, SrcUnpackednessChirho::SrcNoUnpackChirho) }

forall_telescope :: { TelescopeChirho }
    : 'forall' tv_bndrs '.'
        {
            hint_explicit_forall_chirho(p_chirho, @1);
            HsForAllTelescopeChirho::HsForAllInvisChirho($2.into())
        }
    | 'forall' tv_bndrs '->'
        {
            hint_explicit_forall_chirho(p_chirho, @1);
            HsForAllTelescopeChirho::HsForAllVisChirho(plain_binders_chirho(p_chirho, $2.into())?)
        }

ktype :: { LTypeChirho }
    : ctype                         { $1 }
    | ctype '::' kind               { LChirho::boxed_chirho(@$, HsTypeChirho::HsKindSigChirho($1, $3)) }

ctype :: { LTypeChirho }
    : forall_telescope ctype
        { LChirho::boxed_chirho(@$, HsTypeChirho::HsForAllTyChirho { telescope_chirho: $1, body_chirho: $2 }) }
    | context '=>' ctype
        { LChirho::boxed_chirho(@$, HsTypeChirho::HsQualTyChirho { context_chirho: $1, body_chirho: $3 }) }
    | ipvar '::' ctype              { LChirho::boxed_chirho(@$, HsTypeChirho::HsIParamTyChirho($1, $3)) }
    | type                          { $1 }

context :: { LContextChirho }
    : btype                         { check_context_chirho(p_chirho, $1) }

expcontext :: { LEcpChirho }
    : infixexp                      { $1 }

type :: { LTypeChirho }
    : btype %shift                  { $1 }
    | btype '->' ctype
        { LChirho::boxed_chirho(@$, HsTypeChirho::HsFunTyChirho(HsMultAnnChirho::HsUnannotatedChirho, $1, $3)) }
    | btype mult '->' ctype
        {
            hint_linear_chirho(p_chirho, @2);
            LChirho::boxed_chirho(@$, HsTypeChirho::HsFunTyChirho($2, $1, $4))
        }
    | btype '->.' ctype
        {
            hint_linear_chirho(p_chirho, @2);
            LChirho::boxed_chirho(@$, HsTypeChirho::HsFunTyChirho(HsMultAnnChirho::HsLinearAnnChirho, $1, $3))
        }

mult :: { HsMultAnnChirho<LTypeChirho> }
    : PREFIX_PERCENT atype          { mult_ann_chirho($2) }

expmult :: { HsMultAnnChirho<LEcpChirho> }
    : PREFIX_PERCENT aexp           { HsMultAnnChirho::HsExplicitMultChirho($2) }

btype :: { LTypeChirho }
    : infixtype                     { tree_type_chirho(p_chirho, $1)? }

infixtype :: { LTypeTreeChirho }
    : ftype %shift                  { $1 }
    | ftype tyop infixtype
        {
            let (operator_chirho, promotion_chirho) = $2;
            if looks_like_mult_chirho(@1, operator_chirho, @3) {
                hint_linear_chirho(p_chirho, operator_chirho.span_chirho);
            }
            LChirho::boxed_chirho(@$, TypeTreeChirho::OpChirho(promotion_chirho, $1, operator_chirho, $3))
        }
    | unpackedness infixtype
        { LChirho::boxed_chirho(@$, TypeTreeChirho::UnpackednessChirho($1, $2)) }

ftype :: { LTypeTreeChirho }
    : atype                         { Box::new($1.map_chirho(TypeTreeChirho::HeadChirho)) }
    | tyop                          { LChirho::boxed_chirho(@$, TypeTreeChirho::OperatorChirho($1.0)) }
    | ftype tyarg                   { LChirho::boxed_chirho(@$, TypeTreeChirho::AppChirho($1, $2)) }
    | ftype PREFIX_AT atype
        { LChirho::boxed_chirho(@$, TypeTreeChirho::AppKindChirho($1, @2, $3)) }

tyarg :: { LTypeChirho }
    : atype                         { $1 }
    | unpackedness atype            { unpacked_type_chirho($1, $2) }

tyop :: { (LNameChirho, PromotionFlagChirho) }
    : qtyconop                      { ($1, PromotionFlagChirho::NotPromotedChirho) }
    | tyvarop                       { ($1, PromotionFlagChirho::NotPromotedChirho) }
    | SIMPLEQUOTE qconop
        { (placed_chirho(@$, $2.node_chirho), PromotionFlagChirho::IsPromotedChirho) }
    | SIMPLEQUOTE varop
        { (placed_chirho(@$, $2.node_chirho), PromotionFlagChirho::IsPromotedChirho) }

atype :: { LTypeChirho }
    : ntgtycon                      { type_name_chirho(@$, PromotionFlagChirho::NotPromotedChirho, $1) }
    | tyvar %shift                  { type_name_chirho(@$, PromotionFlagChirho::NotPromotedChirho, $1) }
    | '_' %shift                    { LChirho::boxed_chirho(@$, HsTypeChirho::HsWildCardTyChirho) }
    | '*'                           { LChirho::boxed_chirho(@$, HsTypeChirho::HsStarTyChirho) }
    | PREFIX_TILDE atype
        { LChirho::boxed_chirho(@$, bang_type_chirho(SrcStrictnessChirho::SrcLazyChirho, $2)) }
    | PREFIX_BANG atype
        { LChirho::boxed_chirho(@$, bang_type_chirho(SrcStrictnessChirho::SrcStrictChirho, $2)) }
    | '{' fielddecls '}'
        {
            check_record_syntax_chirho(p_chirho, @$);
            LChirho::boxed_chirho(@$, HsTypeChirho::XHsTypeChirho(HsTypePsExtChirho::HsRecTyChirho($2.into())))
        }
    | '(' ')'                       { LChirho::boxed_chirho(@$, tuple_syntax_type_chirho(p_chirho, Vec::new())) }
    | '(' ktype ',' comma_types1 ')'
        { LChirho::boxed_chirho(@$, tuple_syntax_type_chirho(p_chirho, front_chirho($2, $4).into())) }
    | '(#' '#)'
        {
            require_lt_puns_chirho(p_chirho, @$);
            LChirho::boxed_chirho(@$, HsTypeChirho::HsTupleTyChirho(HsTupleSortChirho::HsUnboxedTupleChirho, Vec::new()))
        }
    | '(#' comma_types1 '#)'
        {
            require_lt_puns_chirho(p_chirho, @$);
            LChirho::boxed_chirho(@$, HsTypeChirho::HsTupleTyChirho(HsTupleSortChirho::HsUnboxedTupleChirho, $2.into()))
        }
    | '(#' bar_types2 '#)'
        {
            require_lt_puns_chirho(p_chirho, @$);
            LChirho::boxed_chirho(@$, HsTypeChirho::HsSumTyChirho($2.into()))
        }
    | '[' ktype ']'
        { LChirho::boxed_chirho(@$, list_syntax_type_chirho(p_chirho, @$, Some($2))) }
    | '(' ktype ')'                 { LChirho::boxed_chirho(@$, HsTypeChirho::HsParTyChirho($2)) }
    | SIMPLEQUOTE '(' ')'
        {
            require_lt_puns_chirho(p_chirho, @$);
            LChirho::boxed_chirho(@$, HsTypeChirho::HsExplicitTupleTyChirho(PromotionFlagChirho::IsPromotedChirho, Vec::new()))
        }
    | SIMPLEQUOTE gen_qcon          { type_name_chirho(@$, PromotionFlagChirho::IsPromotedChirho, $2) }
    | SIMPLEQUOTE sysdcon_nolist
        {
            require_lt_puns_chirho(p_chirho, @$);
            type_name_chirho(@$, PromotionFlagChirho::IsPromotedChirho, $2)
        }
    | SIMPLEQUOTE '(' ktype ',' comma_types1 ')'
        {
            require_lt_puns_chirho(p_chirho, @$);
            let parts_chirho = front_chirho($3, $5).into();
            LChirho::boxed_chirho(@$, HsTypeChirho::HsExplicitTupleTyChirho(PromotionFlagChirho::IsPromotedChirho, parts_chirho))
        }
    | '[' ']'                       { LChirho::boxed_chirho(@$, list_syntax_type_chirho(p_chirho, @$, None)) }
    | SIMPLEQUOTE '[' comma_types0 ']'
        {
            require_lt_puns_chirho(p_chirho, @$);
            LChirho::boxed_chirho(@$, HsTypeChirho::HsExplicitListTyChirho(PromotionFlagChirho::IsPromotedChirho, $3.into()))
        }
    | SIMPLEQUOTE var               { type_name_chirho(@$, PromotionFlagChirho::IsPromotedChirho, $2) }
    | quasiquote                    { splice_type_chirho($1) }
    | splice_untyped                { splice_type_chirho($1) }
    | '[' ktype ',' comma_types1 ']'
        {
            let parts_chirho = front_chirho($2, $4).into();
            LChirho::boxed_chirho(@$, HsTypeChirho::HsExplicitListTyChirho(PromotionFlagChirho::NotPromotedChirho, parts_chirho))
        }
    | INTEGER
        { LChirho::boxed_chirho(@$, HsTypeChirho::HsTyLitChirho(HsTyLitChirho::HsNumTyChirho($1.value_chirho))) }
    | CHAR                          { LChirho::boxed_chirho(@$, HsTypeChirho::HsTyLitChirho(HsTyLitChirho::HsCharTyChirho($1))) }
    | STRING                        { LChirho::boxed_chirho(@$, HsTypeChirho::HsTyLitChirho(HsTyLitChirho::HsStrTyChirho($1))) }
    | STRING_MULTI                  { LChirho::boxed_chirho(@$, HsTypeChirho::HsTyLitChirho(HsTyLitChirho::HsStrTyChirho($1))) }
    | QVARID
        { type_name_chirho(
            @$,
            PromotionFlagChirho::NotPromotedChirho,
            placed_chirho(@1, RdrNameChirho::qual_chirho(NameSpaceChirho::TvNameChirho, $1)),
        ) }

inst_type :: { LSigTypeChirho }
    : sigtype                       { $1 }

deriv_types :: { VecDeque<LSigTypeChirho> }
    : sigktype                      { VecDeque::from([$1]) }
    | sigktype ',' deriv_types      { front_chirho($1, $3) }

comma_types0 :: { VecDeque<LTypeChirho> }
    : comma_types1                  { $1 }
    |                               { VecDeque::new() }

comma_types1 :: { VecDeque<LTypeChirho> }
    : ktype                         { VecDeque::from([$1]) }
    | ktype ',' comma_types1        { front_chirho($1, $3) }

bar_types2 :: { VecDeque<LTypeChirho> }
    : ktype '|' ktype               { VecDeque::from([$1, $3]) }
    | ktype '|' bar_types2          { front_chirho($1, $3) }

-- Type variables where they are bound.

tv_bndrs :: { VecDeque<LBinderChirho<SpecificityChirho>> }
    : tv_bndr tv_bndrs              { front_chirho($1, $2) }
    |                               { VecDeque::new() }

tv_bndr :: { LBinderChirho<SpecificityChirho> }
    : tv_bndr_no_braces             { $1 }
    | '{' tyvar '}'
        { placed_chirho(@$, HsTyVarBndrChirho {
            flag_chirho: SpecificityChirho::InferredChirho,
            var_chirho: HsBndrVarChirho::HsBndrVarChirho($2),
            kind_chirho: None,
        }) }
    | '{' tyvar '::' kind '}'
        { placed_chirho(@$, HsTyVarBndrChirho {
            flag_chirho: SpecificityChirho::InferredChirho,
            var_chirho: HsBndrVarChirho::HsBndrVarChirho($2),
            kind_chirho: Some($4),
        }) }

tv_bndr_no_braces :: { LBinderChirho<SpecificityChirho> }
    : tyvar_wc
        { placed_chirho(@$, HsTyVarBndrChirho {
            flag_chirho: SpecificityChirho::SpecifiedChirho,
            var_chirho: $1,
            kind_chirho: None,
        }) }
    | '(' tyvar_wc '::' kind ')'
        { placed_chirho(@$, HsTyVarBndrChirho {
            flag_chirho: SpecificityChirho::SpecifiedChirho,
            var_chirho: $2,
            kind_chirho: Some($4),
        }) }

tyvar_wc :: { HsBndrVarChirho<PsChirho> }
    : tyvar                         { HsBndrVarChirho::HsBndrVarChirho($1) }
    | '_'                           { HsBndrVarChirho::HsBndrWildCardChirho }

-- Functional dependencies.

fds :: { Vec<LChirho<FunDepChirho<PsChirho>>> }
    :                               { Vec::new() }
    | '|' fds1                      { $2 }

fds1 :: { Vec<LChirho<FunDepChirho<PsChirho>>> }
    : fds1 ',' fd                   { push_chirho($1, $3) }
    | fd                            { vec![$1] }

fd :: { LChirho<FunDepChirho<PsChirho>> }
    : varids0 '->' varids0          { placed_chirho(@$, FunDepChirho { from_chirho: $1, to_chirho: $3 }) }

varids0 :: { Vec<LNameChirho> }
    :                               { Vec::new() }
    | varids0 tyvar                 { push_chirho($1, $2) }

kind :: { LTypeChirho }
    : ctype                         { $1 }

-- Constructors: with a signature each, or separated by bars.

gadt_constrlist :: { Vec<LConDeclChirho<PsChirho>> }
    : 'where' '{' gadt_constrs '}'  { check_empty_gadts_chirho(p_chirho, @$, $3.into()) }
    | 'where' vocurly gadt_constrs close
                                    { check_empty_gadts_chirho(p_chirho, @$, $3.into()) }
    |                               { Vec::new() }

gadt_constrs :: { VecDeque<LConDeclChirho<PsChirho>> }
    : gadt_constr ';' gadt_constrs  { front_chirho($1, $3) }
    | gadt_constr                   { VecDeque::from([$1]) }
    |                               { VecDeque::new() }

gadt_constr :: { LConDeclChirho<PsChirho> }
    : optSemi con_list '::' sigtype
        { placed_chirho(cover_chirho(@2, @4), gadt_decl_chirho(p_chirho, $2.into(), $4)) }

constrs :: { Vec<LConDeclChirho<PsChirho>> }
    : '=' constrs1                  { $2 }

constrs1 :: { Vec<LConDeclChirho<PsChirho>> }
    : constrs1 '|' constr           { push_chirho($1, $3) }
    | constr                        { vec![$1] }

constr :: { LConDeclChirho<PsChirho> }
    : forall context '=>' constr_stuff
        { placed_chirho(@$, con_decl_h98_chirho($4.0, $1, Some($2), $4.1)) }
    | forall constr_stuff
        { placed_chirho(@$, con_decl_h98_chirho($2.0, $1, None, $2.1)) }

forall :: { Option<Vec<LBinderChirho<SpecificityChirho>>> }
    : 'forall' tv_bndrs '.'         { Some($2.into()) }
    |                               { None }

constr_stuff :: { (LNameChirho, HsConDeclH98DetailsChirho<PsChirho>) }
    : infixtype                     { tree_constructor_chirho(p_chirho, $1)?.parts_chirho() }
    | '(#' usum_constr '#)'
        {
            let (field_chirho, tag_chirho, arity_chirho) = $2;
            let name_chirho = RdrNameChirho::wired_chirho(WiredThingChirho::SumDataConChirho(tag_chirho - 1, arity_chirho));
            (
                LChirho::no_place_chirho(name_chirho),
                HsConDetailsChirho::PrefixConChirho(vec![plain_field_chirho(field_chirho)]),
            )
        }

usum_constr :: { (LTypeChirho, usize, usize) }
    : ktype bars                    { ($1, 1, $2 + 1) }
    | bars ktype bars0              { ($2, $1 + 1, $1 + $3 + 1) }

fielddecls :: { VecDeque<LChirho<HsConDeclRecFieldChirho<PsChirho>>> }
    :                               { VecDeque::new() }
    | fielddecls1                   { $1 }

fielddecls1 :: { VecDeque<LChirho<HsConDeclRecFieldChirho<PsChirho>>> }
    : fielddecl ',' fielddecls1     { front_chirho($1, $3) }
    | fielddecl                     { VecDeque::from([$1]) }

fielddecl :: { LChirho<HsConDeclRecFieldChirho<PsChirho>> }
    : sig_vars '::' ctype
        { placed_chirho(@$, HsConDeclRecFieldChirho {
            names_chirho: field_occurrences_chirho($1),
            spec_chirho: plain_field_chirho($3),
        }) }
    | sig_vars PREFIX_PERCENT atype '::' ctype
        { placed_chirho(@$, HsConDeclRecFieldChirho {
            names_chirho: field_occurrences_chirho($1),
            spec_chirho: con_decl_field_chirho(mult_ann_chirho($3), $5),
        }) }

-- Deriving clauses.

maybe_derivings :: { DerivingChirho }
    :                               { Vec::new() }
    | derivings                     { $1 }

derivings :: { DerivingChirho }
    : derivings deriving            { push_chirho($1, $2) }
    | deriving                      { vec![$1] }

deriving :: { LChirho<HsDerivingClauseChirho<PsChirho>> }
    : 'deriving' deriv_clause_types
        { placed_chirho(@$, HsDerivingClauseChirho { strategy_chirho: None, types_chirho: $2 }) }
    | 'deriving' deriv_strategy_no_via deriv_clause_types
        { placed_chirho(@$, HsDerivingClauseChirho { strategy_chirho: Some($2), types_chirho: $3 }) }
    | 'deriving' deriv_clause_types deriv_strategy_via
        { placed_chirho(@$, HsDerivingClauseChirho { strategy_chirho: Some($3), types_chirho: $2 }) }

deriv_clause_types :: { LChirho<Vec<LSigTypeChirho>> }
    : qtycon
        {
            let class_chirho = type_name_chirho(@$, PromotionFlagChirho::NotPromotedChirho, $1);
            placed_chirho(@$, vec![sig_type_chirho(class_chirho)])
        }
    | '(' ')'                       { placed_chirho(@$, Vec::new()) }
    | '(' deriv_types ')'           { placed_chirho(@$, $2.into()) }
