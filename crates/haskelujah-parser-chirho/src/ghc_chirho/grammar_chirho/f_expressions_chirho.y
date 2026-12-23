-- For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

-- Expressions, and with them patterns and arrow commands, which look the same until more
-- is read; from GHC 9.14.1's `Parser.y`.
-- workflow: next-pipeline-chirho/front-end-chirho/parse-chirho (grammar)

quasiquote :: { LChirho<HsUntypedSpliceChirho<PsChirho>> }
    : TH_QUASIQUOTE                 { placed_chirho(@1, quasi_quote_chirho($1)) }
    | TH_QQUASIQUOTE                { placed_chirho(@1, quasi_quote_chirho($1)) }

exp :: { LEcpChirho }
    : exp_gen(infixexp)             { $1 }

exp2 :: { LEcpChirho }
    : exp_gen(infixexp2)            { $1 }

exp_gen(IEXP) :: { LEcpChirho }
    : IEXP '::' ctype               { LChirho::boxed_chirho(@$, EcpChirho::TySigChirho($1, $3)) }
    | IEXP '-<' exp_gen(IEXP)
        {
            let arrow_chirho = expression_chirho(p_chirho, $1)?;
            let argument_chirho = expression_chirho(p_chirho, $3)?;
            arrow_application_chirho(@$, arrow_chirho, argument_chirho, HsArrAppTypeChirho::HsFirstOrderAppChirho, true)
        }
    | IEXP '>-' exp_gen(IEXP)
        {
            let argument_chirho = expression_chirho(p_chirho, $1)?;
            let arrow_chirho = expression_chirho(p_chirho, $3)?;
            arrow_application_chirho(@$, arrow_chirho, argument_chirho, HsArrAppTypeChirho::HsFirstOrderAppChirho, false)
        }
    | IEXP '-<<' exp_gen(IEXP)
        {
            let arrow_chirho = expression_chirho(p_chirho, $1)?;
            let argument_chirho = expression_chirho(p_chirho, $3)?;
            arrow_application_chirho(@$, arrow_chirho, argument_chirho, HsArrAppTypeChirho::HsHigherOrderAppChirho, true)
        }
    | IEXP '>>-' exp_gen(IEXP)
        {
            let argument_chirho = expression_chirho(p_chirho, $1)?;
            let arrow_chirho = expression_chirho(p_chirho, $3)?;
            arrow_application_chirho(@$, arrow_chirho, argument_chirho, HsArrAppTypeChirho::HsHigherOrderAppChirho, false)
        }
    | IEXP %shift                   { $1 }
    | exp_prag(exp_gen(IEXP))       { $1 }
    | 'type' atype                  { LChirho::boxed_chirho(@$, EcpChirho::EmbTyChirho($2)) }

infixexp2 :: { LEcpChirho }
    : infixexp %shift               { $1 }
    | infixexp '->' infixexp2
        { LChirho::boxed_chirho(@$, EcpChirho::ArrowChirho($1, HsMultAnnChirho::HsUnannotatedChirho, $3)) }
    | infixexp expmult '->' infixexp2
        {
            hint_linear_chirho(p_chirho, @2);
            LChirho::boxed_chirho(@$, EcpChirho::ArrowChirho($1, $2, $4))
        }
    | infixexp '->.' infixexp2
        {
            hint_linear_chirho(p_chirho, @2);
            LChirho::boxed_chirho(@$, EcpChirho::ArrowChirho($1, HsMultAnnChirho::HsLinearAnnChirho, $3))
        }
    | expcontext '=>' infixexp2     { LChirho::boxed_chirho(@$, EcpChirho::QualChirho($1, $3)) }
    | forall_telescope infixexp2    { LChirho::boxed_chirho(@$, EcpChirho::ForallChirho($1, $2)) }

infixexp :: { LEcpChirho }
    : exp10                         { $1 }
    | infixexp qop exp10p           { LChirho::boxed_chirho(@$, EcpChirho::OpAppChirho($1, $2, $3)) }

exp10p :: { LEcpChirho }
    : exp10                         { $1 }
    | exp_prag(exp10p)              { $1 }

exp_prag(E) :: { LEcpChirho }
    : prag_e E
        {
            let body_chirho = expression_chirho(p_chirho, $2)?;
            sure_expression_chirho(@$, HsExprChirho::HsPragSCCChirho($1, body_chirho))
        }

exp10 :: { LEcpChirho }
    : '-' fexp %shift               { LChirho::boxed_chirho(@$, EcpChirho::NegAppChirho($2)) }
    | fexp %shift                   { $1 }

-- Whether a semicolon stands here.
optSemi :: { bool }
    : ';'                           { true }
    |                               { false }

prag_e :: { HsTextChirho }
    : '{-# SCC' STRING '#-}'        { cost_centre_chirho(p_chirho, @2, $2)? }
    | '{-# SCC' VARID '#-}'         { HsTextChirho::from($2.text_chirho()) }

fexp :: { LEcpChirho }
    : fexp aexp                     { LChirho::boxed_chirho(@$, EcpChirho::AppChirho($1, $2)) }
    | fexp PREFIX_AT atype          { LChirho::boxed_chirho(@$, EcpChirho::AppTypeChirho($1, $3)) }
    | 'static' aexp
        {
            let body_chirho = expression_chirho(p_chirho, $2)?;
            sure_expression_chirho(@$, HsExprChirho::HsStaticChirho((), body_chirho))
        }
    | aexp                          { $1 }

aexp :: { LEcpChirho }
    : qvar TIGHT_INFIX_AT aexp      { LChirho::boxed_chirho(@$, EcpChirho::AsPatChirho($1, $3)) }
    | PREFIX_TILDE aexp             { LChirho::boxed_chirho(@$, EcpChirho::LazyPatChirho($2)) }
    | PREFIX_BANG aexp              { LChirho::boxed_chirho(@$, EcpChirho::BangPatChirho($2)) }
    | PREFIX_MINUS aexp             { LChirho::boxed_chirho(@$, EcpChirho::NegAppChirho($2)) }
    | 'let' binds 'in' exp          { LChirho::boxed_chirho(@$, EcpChirho::LetChirho($2, $4)) }
    | '\\' argpats '->' exp
        {
            let match_chirho = MatchChirho {
                context_chirho: HsMatchContextChirho::LamAltChirho(HsLamVariantChirho::LamSingleChirho),
                patterns_chirho: placed_chirho(@2, $2.into()),
                grhss_chirho: GRHSsChirho {
                    alternatives_chirho: vec![unguarded_chirho(cover_chirho(@3, @4), $4)],
                    locals_chirho: HsLocalBindsChirho::EmptyLocalBindsChirho,
                },
            };
            let matches_chirho = placed_chirho(@$, vec![placed_chirho(@$, match_chirho)]);
            LChirho::boxed_chirho(@$, EcpChirho::LamChirho(HsLamVariantChirho::LamSingleChirho, matches_chirho))
        }
    | '\\' 'lcase' altslist(pats1)
        { LChirho::boxed_chirho(@$, EcpChirho::LamChirho(HsLamVariantChirho::LamCaseChirho, $3)) }
    | '\\' 'lcases' altslist(argpats)
        { LChirho::boxed_chirho(@$, EcpChirho::LamChirho(HsLamVariantChirho::LamCasesChirho, $3)) }
    | 'if' exp optSemi 'then' exp optSemi 'else' exp
        {
            let condition_chirho = expression_chirho(p_chirho, $2)?;
            LChirho::boxed_chirho(@$, EcpChirho::IfChirho {
                condition_chirho,
                then_chirho: $5,
                else_chirho: $8,
                semicolons_chirho: $3 || $6,
            })
        }
    | 'if' ifgdpats
        {
            hint_multi_way_if_chirho(p_chirho, @1);
            sure_expression_chirho(@$, HsExprChirho::HsMultiIfChirho($2))
        }
    | 'case' exp 'of' altslist(pats1)
        {
            let scrutinee_chirho = expression_chirho(p_chirho, $2)?;
            LChirho::boxed_chirho(@$, EcpChirho::CaseChirho(scrutinee_chirho, $4))
        }
    | DO stmtlist
        {
            let module_chirho = qualified_do_chirho(p_chirho, @1, $1);
            LChirho::boxed_chirho(@$, EcpChirho::DoChirho(module_chirho, $2))
        }
    | MDO stmtlist
        {
            let module_chirho = qualified_do_chirho(p_chirho, @1, $1);
            let statements_chirho = expression_statements_chirho(p_chirho, $2)?;
            sure_expression_chirho(@$, HsExprChirho::HsDoChirho(
                HsDoFlavourChirho::MDoExprChirho(module_chirho),
                statements_chirho,
            ))
        }
    | 'proc' aexp '->' exp
        {
            let pattern_chirho = pattern_chirho(p_chirho, $2)?;
            let command_chirho = command_chirho(p_chirho, $4)?;
            let top_chirho = placed_chirho(@$, HsCmdTopChirho { ext_chirho: (), command_chirho });
            sure_expression_chirho(@$, HsExprChirho::HsProcChirho(pattern_chirho, top_chirho))
        }
    | aexp1                         { $1 }

aexp1 :: { LEcpChirho }
    : aexp1 '{' fbinds '}'          { LChirho::boxed_chirho(@$, EcpChirho::RecordChirho($1, $3)) }
    | aexp1 TIGHT_INFIX_PROJ field
        {
            let record_chirho = expression_chirho(p_chirho, $1)?;
            sure_expression_chirho(@$, HsExprChirho::HsGetFieldChirho(record_chirho, dotted_chirho(@2, $3)))
        }
    | aexp2                         { $1 }

aexp2 :: { LEcpChirho }
    : qvar                          { LChirho::boxed_chirho(@$, EcpChirho::VarChirho($1)) }
    | qcon                          { LChirho::boxed_chirho(@$, EcpChirho::VarChirho($1)) }
    | ipvar %shift                  { sure_expression_chirho(@$, HsExprChirho::HsIPVarChirho($1.node_chirho)) }
    | overloaded_label              { sure_expression_chirho(@$, HsExprChirho::HsOverLabelChirho($1)) }
    | literal                       { LChirho::boxed_chirho(@$, EcpChirho::LitChirho($1)) }
    | INTEGER
        { LChirho::boxed_chirho(@$, EcpChirho::OverLitChirho(OverLitValChirho::HsIntegralChirho($1))) }
    | RATIONAL
        { LChirho::boxed_chirho(@$, EcpChirho::OverLitChirho(OverLitValChirho::HsFractionalChirho($1))) }
    | '(' texp ')'                  { LChirho::boxed_chirho(@$, EcpChirho::ParChirho($2)) }
    | '(' tup_exprs ')'
        { LChirho::boxed_chirho(@$, EcpChirho::SumOrTupleChirho(BoxityChirho::BoxedChirho, $2)) }
    | '(' orpats(exp2) ')'
        {
            hint_or_pats_chirho(p_chirho, @2);
            let pattern_chirho = LChirho::boxed_chirho(@2, PatChirho::OrPatChirho($2.into()));
            LChirho::boxed_chirho(@$, EcpChirho::PatChirho(PatChirho::ParPatChirho(pattern_chirho)))
        }
    | '(' projection ')'            { sure_expression_chirho(@$, HsExprChirho::HsProjectionChirho($2)) }
    | '(#' texp '#)'
        {
            let parts_chirho = SumOrTupleChirho::TupleChirho(vec![Some($2)]);
            LChirho::boxed_chirho(@$, EcpChirho::SumOrTupleChirho(BoxityChirho::UnboxedChirho, parts_chirho))
        }
    | '(#' tup_exprs '#)'
        { LChirho::boxed_chirho(@$, EcpChirho::SumOrTupleChirho(BoxityChirho::UnboxedChirho, $2)) }
    | '[' list ']'                  { LChirho::boxed_chirho(@$, $2) }
    | '_'                           { LChirho::boxed_chirho(@$, EcpChirho::WildCardChirho) }
    | splice_untyped                { LChirho::boxed_chirho(@$, EcpChirho::SpliceChirho($1.node_chirho)) }
    | splice_typed                  { sure_expression_chirho(@$, HsExprChirho::HsTypedSpliceChirho((), $1)) }
    | SIMPLEQUOTE qvar              { quote_chirho(@$, HsQuoteChirho::VarBrChirho(true, $2)) }
    | SIMPLEQUOTE qcon              { quote_chirho(@$, HsQuoteChirho::VarBrChirho(true, $2)) }
    | TH_TY_QUOTE tyvar             { quote_chirho(@$, HsQuoteChirho::VarBrChirho(false, $2)) }
    | TH_TY_QUOTE gtycon            { quote_chirho(@$, HsQuoteChirho::VarBrChirho(false, $2)) }
    | TH_TY_QUOTE %shift
        { p_chirho.fatal_chirho(@1, PsErrorChirho::PsErrEmptyDoubleQuotesChirho)? }
    | '[|' exp '|]'
        { quote_chirho(@$, HsQuoteChirho::ExpBrChirho(expression_chirho(p_chirho, $2)?)) }
    | '[||' exp '||]'
        {
            let body_chirho = expression_chirho(p_chirho, $2)?;
            sure_expression_chirho(@$, HsExprChirho::HsTypedBracketChirho((), body_chirho))
        }
    | '[t|' ktype '|]'              { quote_chirho(@$, HsQuoteChirho::TypBrChirho($2)) }
    | '[p|' infixexp '|]'           { quote_chirho(@$, HsQuoteChirho::PatBrChirho(pattern_chirho(p_chirho, $2)?)) }
    | '[d|' cvtopbody '|]'          { quote_chirho(@$, HsQuoteChirho::DecBrLChirho($2)) }
    | quasiquote                    { LChirho::boxed_chirho(@$, EcpChirho::SpliceChirho($1.node_chirho)) }
    | '(|' aexp cmdargs '|)'
        {
            let operator_chirho = expression_chirho(p_chirho, $2)?;
            LChirho::boxed_chirho(@$, EcpChirho::CmdChirho(HsCmdChirho::HsCmdArrFormChirho(
                (),
                operator_chirho,
                LexicalFixityChirho::PrefixChirho,
                $3,
            )))
        }

projection :: { Vec<LChirho<FieldLabelChirho>> }
    : projection TIGHT_INFIX_PROJ field
                                    { push_chirho($1, dotted_chirho(@2, $3)) }
    | PREFIX_PROJ field             { vec![dotted_chirho(@1, $2)] }

-- Splices.

splice_exp :: { LExprChirho }
    : splice_untyped                { LChirho::boxed_chirho(@$, HsExprChirho::HsUntypedSpliceChirho((), $1.node_chirho)) }
    | splice_typed                  { LChirho::boxed_chirho(@$, HsExprChirho::HsTypedSpliceChirho((), $1)) }

splice_untyped :: { LChirho<HsUntypedSpliceChirho<PsChirho>> }
    : PREFIX_DOLLAR aexp2
        {
            let body_chirho = expression_chirho(p_chirho, $2)?;
            placed_chirho(@$, HsUntypedSpliceChirho::HsUntypedSpliceExprChirho(body_chirho))
        }

splice_typed :: { LExprChirho }
    : PREFIX_DOLLAR_DOLLAR aexp2    { expression_chirho(p_chirho, $2)? }

-- Arrow commands.

cmdargs :: { Vec<LChirho<HsCmdTopChirho<PsChirho>>> }
    : cmdargs acmd                  { push_chirho($1, $2) }
    |                               { Vec::new() }

acmd :: { LChirho<HsCmdTopChirho<PsChirho>> }
    : aexp
        {
            let command_chirho = command_chirho(p_chirho, $1)?;
            check_block_command_chirho(p_chirho, &command_chirho);
            placed_chirho(@$, HsCmdTopChirho { ext_chirho: (), command_chirho })
        }

cvtopbody :: { Vec<LDeclChirho> }
    : '{' cvtopdecls0 '}'           { $2 }
    | vocurly cvtopdecls0 close     { $2 }

cvtopdecls0 :: { Vec<LDeclChirho> }
    : topdecls_semi                 { cv_top_decls_chirho($1) }
    | topdecls                      { cv_top_decls_chirho($1) }

-- What stands between parentheses.

texp :: { LEcpChirho }
    : exp2                          { $1 }
    | infixexp qop
        {
            let left_chirho = expression_chirho(p_chirho, $1)?;
            reject_pragma_chirho(p_chirho, &left_chirho);
            sure_expression_chirho(@$, HsExprChirho::SectionLChirho(left_chirho, infix_expression_chirho($2)))
        }
    | qopm infixexp                 { LChirho::boxed_chirho(@$, EcpChirho::SectionRChirho($1, $2)) }

orpats(EXP) :: { VecDeque<LPatternChirho> }
    : EXP %shift                    { VecDeque::from([pattern_chirho(p_chirho, $1)?]) }
    | EXP ';' orpats(EXP)           { front_chirho(pattern_chirho(p_chirho, $1)?, $3) }

tup_exprs :: { SumOrTupleChirho<LEcpChirho> }
    : texp commas_tup_tail          { SumOrTupleChirho::TupleChirho(front_chirho(Some($1), $2).into()) }
    | commas tup_tail               { SumOrTupleChirho::TupleChirho(absent_parts_chirho($1, $2).into()) }
    | texp bars
        { SumOrTupleChirho::SumChirho { tag_chirho: 1, arity_chirho: $2 + 1, body_chirho: $1 } }
    | bars texp bars0
        { SumOrTupleChirho::SumChirho { tag_chirho: $1 + 1, arity_chirho: $1 + $3 + 1, body_chirho: $2 } }

commas_tup_tail :: { VecDeque<Option<LEcpChirho>> }
    : commas tup_tail               { absent_parts_chirho($1 - 1, $2) }

tup_tail :: { VecDeque<Option<LEcpChirho>> }
    : texp commas_tup_tail          { front_chirho(Some($1), $2) }
    | texp                          { VecDeque::from([Some($1)]) }
    | %shift                        { VecDeque::from([None]) }

-- What stands between square brackets.

list :: { EcpChirho }
    : texp                          { EcpChirho::ExplicitListChirho(vec![$1]) }
    | lexps                         { EcpChirho::ExplicitListChirho($1) }
    | texp '..'
        {
            let from_chirho = expression_chirho(p_chirho, $1)?;
            sequence_chirho(ArithSeqInfoChirho::FromChirho(from_chirho))
        }
    | texp ',' exp2 '..'
        {
            let from_chirho = expression_chirho(p_chirho, $1)?;
            let then_chirho = expression_chirho(p_chirho, $3)?;
            sequence_chirho(ArithSeqInfoChirho::FromThenChirho(from_chirho, then_chirho))
        }
    | texp '..' exp2
        {
            let from_chirho = expression_chirho(p_chirho, $1)?;
            let to_chirho = expression_chirho(p_chirho, $3)?;
            sequence_chirho(ArithSeqInfoChirho::FromToChirho(from_chirho, to_chirho))
        }
    | texp ',' exp2 '..' exp2
        {
            let from_chirho = expression_chirho(p_chirho, $1)?;
            let then_chirho = expression_chirho(p_chirho, $3)?;
            let to_chirho = expression_chirho(p_chirho, $5)?;
            sequence_chirho(ArithSeqInfoChirho::FromThenToChirho(from_chirho, then_chirho, to_chirho))
        }
    | texp '|' flattenedpquals
        {
            let body_chirho = expression_chirho(p_chirho, $1)?;
            comprehension_chirho(p_chirho, body_chirho, $3)
        }

lexps :: { Vec<LEcpChirho> }
    : lexps ',' texp                { push_chirho($1, $3) }
    | texp ',' texp                 { vec![$1, $3] }

-- Comprehensions.

flattenedpquals :: { Vec<LStatementChirho<LExprChirho>> }
    : pquals                        { parallel_statements_chirho(@1, $1) }

pquals :: { VecDeque<Vec<LStatementChirho<LExprChirho>>> }
    : squals '|' pquals             { front_chirho($1, $3) }
    | squals                        { VecDeque::from([$1]) }

squals :: { Vec<LStatementChirho<LExprChirho>> }
    : squals ',' transformqual      { vec![placed_chirho(@$, transform_statement_chirho($1, $3))] }
    | squals ',' qual               { push_chirho($1, expression_statement_chirho(p_chirho, $3)?) }
    | transformqual                 { vec![placed_chirho(@$, transform_statement_chirho(Vec::new(), $1))] }
    | qual                          { vec![expression_statement_chirho(p_chirho, $1)?] }

transformqual :: { TransformChirho }
    : 'then' exp
        { TransformChirho {
            form_chirho: TransFormChirho::ThenFormChirho,
            using_chirho: expression_chirho(p_chirho, $2)?,
            by_chirho: None,
        } }
    | 'then' exp 'by' exp
        { TransformChirho {
            form_chirho: TransFormChirho::ThenFormChirho,
            using_chirho: expression_chirho(p_chirho, $2)?,
            by_chirho: Some(expression_chirho(p_chirho, $4)?),
        } }
    | 'then' 'group' 'using' exp
        { TransformChirho {
            form_chirho: TransFormChirho::GroupFormChirho,
            using_chirho: expression_chirho(p_chirho, $4)?,
            by_chirho: None,
        } }
    | 'then' 'group' 'by' exp 'using' exp
        { TransformChirho {
            form_chirho: TransFormChirho::GroupFormChirho,
            by_chirho: Some(expression_chirho(p_chirho, $4)?),
            using_chirho: expression_chirho(p_chirho, $6)?,
        } }

guardquals :: { Vec<LStatementChirho<LExprChirho>> }
    : guardquals1                   { $1 }

guardquals1 :: { Vec<LStatementChirho<LExprChirho>> }
    : guardquals1 ',' qual          { push_chirho($1, expression_statement_chirho(p_chirho, $3)?) }
    | qual                          { vec![expression_statement_chirho(p_chirho, $1)?] }

-- Alternatives of a case or a lambda.

altslist(PATS) :: { LMatchesChirho<LEcpChirho> }
    : '{' alts(PATS) '}'            { placed_chirho(@$, $2) }
    | vocurly alts(PATS) close      { placed_chirho(@$, $2) }
    | '{' '}'                       { placed_chirho(@$, Vec::new()) }
    | vocurly close                 { placed_chirho(@$, Vec::new()) }

alts(PATS) :: { Vec<LMatchChirho<PsChirho, LEcpChirho>> }
    : alts1(PATS)                   { $1 }
    | ';' alts(PATS)                { $2 }

alts1(PATS) :: { Vec<LMatchChirho<PsChirho, LEcpChirho>> }
    : alts1(PATS) ';' alt(PATS)     { push_chirho($1, $3) }
    | alts1(PATS) ';'               { $1 }
    | alt(PATS)                     { vec![$1] }

alt(PATS) :: { LMatchChirho<PsChirho, LEcpChirho> }
    : PATS alt_rhs
        { placed_chirho(@$, MatchChirho {
            context_chirho: HsMatchContextChirho::CaseAltChirho,
            patterns_chirho: placed_chirho(@1, $1.into()),
            grhss_chirho: $2,
        }) }

alt_rhs :: { RightSidesChirho<LEcpChirho> }
    : ralt wherebinds               { GRHSsChirho { alternatives_chirho: $1, locals_chirho: $2 } }

ralt :: { Vec<LRightSideChirho<LEcpChirho>> }
    : '->' exp                      { vec![unguarded_chirho(@$, $2)] }
    | gdpats                        { $1 }

gdpats :: { Vec<LRightSideChirho<LEcpChirho>> }
    : gdpats gdpat                  { push_chirho($1, $2) }
    | gdpat                         { vec![$1] }

ifgdpats :: { Vec<LRightSideChirho<LExprChirho>> }
    : '{' gdpats '}'                { expression_sides_chirho(p_chirho, $2)? }
    | gdpats close                  { expression_sides_chirho(p_chirho, $1)? }

gdpat :: { LRightSideChirho<LEcpChirho> }
    : '|' guardquals '->' exp
        { placed_chirho(@$, GRHSChirho { guards_chirho: $2, body_chirho: $4 }) }

-- Patterns.

pat_syn_pat :: { LPatternChirho }
    : exp                           { pattern_chirho(p_chirho, $1)? }

pat :: { LPatternChirho }
    : orpats(exp)                   { or_pattern_chirho(p_chirho, @1, $1) }

pats1 :: { VecDeque<LPatternChirho> }
    : pat                           { VecDeque::from([$1]) }

bindpat :: { LPatternChirho }
    : exp                           { pattern_chirho(p_chirho, $1)? }

argpat :: { LPatternChirho }
    : apat                          { $1 }
    | PREFIX_AT atype               { LChirho::boxed_chirho(@$, PatChirho::InvisPatChirho(ty_pat_chirho($2))) }

argpats :: { VecDeque<LPatternChirho> }
    : argpat argpats                { front_chirho($1, $2) }
    |                               { VecDeque::new() }

apat :: { LPatternChirho }
    : aexp                          { pattern_chirho(p_chirho, $1)? }

-- Statements.

stmtlist :: { LStatementsChirho<LEcpChirho> }
    : '{' stmts '}'                 { placed_chirho(@$, $2) }
    | vocurly stmts close           { placed_chirho(@$, $2) }

stmts :: { Vec<LStatementChirho<LEcpChirho>> }
    : stmts ';' stmt                { push_chirho($1, $3) }
    | stmts ';'                     { $1 }
    | stmt                          { vec![$1] }
    |                               { Vec::new() }

maybe_stmt :: { Option<LStatementChirho<LExprChirho>> }
    : stmt                          { Some(expression_statement_chirho(p_chirho, $1)?) }
    |                               { None }

e_stmt :: { LStatementChirho<LExprChirho> }
    : stmt                          { expression_statement_chirho(p_chirho, $1)? }

stmt :: { LStatementChirho<LEcpChirho> }
    : qual                          { $1 }
    | 'rec' stmtlist                { placed_chirho(@$, recursive_statement_chirho($2)) }

qual :: { LStatementChirho<LEcpChirho> }
    : bindpat '<-' exp
        { placed_chirho(@$, StmtChirho::BindStmtChirho {
            pattern_chirho: $1,
            body_chirho: $3,
            bind_chirho: (),
            fail_chirho: None,
        }) }
    | exp
        { placed_chirho(@$, StmtChirho::BodyStmtChirho {
            body_chirho: $1,
            then_chirho: (),
            guard_chirho: (),
        }) }
    | 'let' binds                   { placed_chirho(@$, StmtChirho::LetStmtChirho($2)) }

-- Fields of a record.

fbinds :: { FbindsChirho<LEcpChirho> }
    : fbinds1                       { FbindsChirho { fields_chirho: $1.0.into(), dotdot_chirho: $1.1 } }
    |                               { FbindsChirho { fields_chirho: Vec::new(), dotdot_chirho: None } }

fbinds1 :: { (VecDeque<FbindChirho<LEcpChirho>>, Option<SpanChirho>) }
    : fbind ',' fbinds1             { (front_chirho($1, $3.0), $3.1) }
    | fbind                         { (VecDeque::from([$1]), None) }
    | '..'                          { (VecDeque::new(), Some(@1)) }

fbind :: { FbindChirho<LEcpChirho> }
    : qvar '=' texp
        { FbindChirho::FieldChirho(placed_chirho(@$, HsFieldBindChirho {
            lhs_chirho: field_occurrence_chirho($1),
            rhs_chirho: $3,
            pun_chirho: false,
        })) }
    | qvar
        { FbindChirho::FieldChirho(placed_chirho(@$, HsFieldBindChirho {
            lhs_chirho: field_occurrence_chirho($1),
            rhs_chirho: LChirho::boxed_chirho(
                SpanChirho::DUMMY_CHIRHO,
                EcpChirho::VarChirho(LChirho::no_place_chirho(pun_name_chirho())),
            ),
            pun_chirho: true,
        })) }
    | field TIGHT_INFIX_PROJ fieldToUpdate '=' texp
        {
            let path_chirho = field_path_chirho($1, @2, $3);
            FbindChirho::ProjectionChirho(placed_chirho(@$, HsFieldBindChirho {
                lhs_chirho: placed_chirho(cover_chirho(@1, @3), path_chirho),
                rhs_chirho: $5,
                pun_chirho: false,
            }))
        }
    | field TIGHT_INFIX_PROJ fieldToUpdate
        {
            let path_chirho = field_path_chirho($1, @2, $3);
            let value_chirho = last_field_chirho(&path_chirho);
            FbindChirho::ProjectionChirho(placed_chirho(@$, HsFieldBindChirho {
                lhs_chirho: placed_chirho(@$, path_chirho),
                rhs_chirho: value_chirho,
                pun_chirho: true,
            }))
        }

fieldToUpdate :: { Vec<LChirho<FieldLabelChirho>> }
    : fieldToUpdate TIGHT_INFIX_PROJ field
                                    { push_chirho($1, dotted_chirho(@2, $3)) }
    | field                         { vec![$1] }

-- Implicit parameters and labels.

dbinds :: { Vec<LIPBindChirho<PsChirho>> }
    : dbinds ';' dbind              { push_chirho($1, $3) }
    | dbinds ';'                    { $1 }
    | dbind                         { vec![$1] }

dbind :: { LIPBindChirho<PsChirho> }
    : ipvar '=' exp
        { placed_chirho(@$, IPBindChirho {
            name_chirho: $1,
            value_chirho: expression_chirho(p_chirho, $3)?,
        }) }

ipvar :: { LChirho<HsIPNameChirho> }
    : IPDUPVARID                    { placed_chirho(@1, HsIPNameChirho($1)) }

overloaded_label :: { HsTextChirho }
    : LABELVARID                    { $1 }
