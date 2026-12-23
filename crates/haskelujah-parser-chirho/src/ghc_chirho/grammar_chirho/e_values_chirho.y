-- For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

-- Equations and signatures, from GHC 9.14.1's `Parser.y`.
-- workflow: next-pipeline-chirho/front-end-chirho/parse-chirho (grammar)

decl_no_th :: { LDeclChirho }
    : sigdecl                       { $1 }
    | infixexp opt_sig rhs
        {
            let lhs_chirho = pattern_builder_chirho(p_chirho, $1)?;
            let multiplicity_chirho = HsMultAnnChirho::HsUnannotatedChirho;
            let bind_chirho = check_val_def_chirho(p_chirho, @$, lhs_chirho, multiplicity_chirho, $2, $3)?;
            placed_chirho(@$, HsDeclChirho::ValDChirho(bind_chirho))
        }
    | PREFIX_PERCENT atype infixexp opt_sig rhs
        {
            let lhs_chirho = pattern_builder_chirho(p_chirho, $3)?;
            let bind_chirho = check_val_def_chirho(p_chirho, @$, lhs_chirho, mult_ann_chirho($2), $4, $5)?;
            placed_chirho(@$, HsDeclChirho::ValDChirho(bind_chirho))
        }
    | pattern_synonym_decl          { $1 }

decl :: { LDeclChirho }
    : decl_no_th                    { $1 }
    | splice_exp                    { splice_decl_chirho($1) }

rhs :: { RightSidesChirho<LExprChirho> }
    : '=' exp wherebinds
        {
            let body_chirho = expression_chirho(p_chirho, $2)?;
            GRHSsChirho {
                alternatives_chirho: vec![unguarded_chirho(cover_chirho(@1, @2), body_chirho)],
                locals_chirho: $3,
            }
        }
    | gdrhs wherebinds              { GRHSsChirho { alternatives_chirho: $1, locals_chirho: $2 } }

gdrhs :: { Vec<LRightSideChirho<LExprChirho>> }
    : gdrhs gdrh                    { push_chirho($1, $2) }
    | gdrh                          { vec![$1] }

gdrh :: { LRightSideChirho<LExprChirho> }
    : '|' guardquals '=' exp
        { placed_chirho(@$, GRHSChirho {
            guards_chirho: $2,
            body_chirho: expression_chirho(p_chirho, $4)?,
        }) }

sigdecl :: { LDeclChirho }
    : infixexp '::' sigtype
        {
            let name_chirho = expression_chirho(p_chirho, $1)?;
            let name_chirho = check_val_sig_lhs_chirho(p_chirho, &name_chirho)?;
            signature_decl_chirho(@$, type_signature_chirho(vec![name_chirho], $3))
        }
    | var ',' sig_vars '::' sigtype
        {
            let mut names_chirho = vec![$1];
            names_chirho.extend($3);
            signature_decl_chirho(@$, type_signature_chirho(names_chirho, $5))
        }
    | infix prec namespace_spec ops
        {
            let names_chirho = $4;
            let mut level_chirho = FixityChirho::MAX_PRECEDENCE_CHIRHO;
            if let Some(precedence_chirho) = $2 {
                level_chirho = precedence_chirho.node_chirho;
                check_precedence_chirho(p_chirho, precedence_chirho, &names_chirho)?;
            }
            signature_decl_chirho(@$, SigChirho::FixSigChirho(FixitySigChirho {
                namespace_chirho: $3,
                names_chirho,
                fixity_chirho: FixityChirho::new_chirho(level_chirho, $1),
            }))
        }
    | pattern_synonym_sig           { signature_decl_chirho(@$, $1) }
    | '{-# COMPLETE' qcon_list opt_tyconsig '#-}'
        { signature_decl_chirho(@$, SigChirho::CompleteMatchSigChirho($2.into(), $3)) }
    | '{-# INLINE' activation qvarcon '#-}'
        { signature_decl_chirho(@$, SigChirho::InlineSigChirho($3, inline_pragma_chirho($1, $2))) }
    | '{-# OPAQUE' qvar '#-}'
        {
            let kind_chirho = (InlineSpecChirho::OpaqueChirho, RuleMatchInfoChirho::FunLikeChirho);
            signature_decl_chirho(@$, SigChirho::InlineSigChirho($2, inline_pragma_chirho(kind_chirho, None)))
        }
    | '{-# SCC' qvar '#-}'
        { signature_decl_chirho(@$, SigChirho::SCCFunSigChirho($2, None)) }
    | '{-# SCC' qvar STRING '#-}'
        {
            let label_chirho = cost_centre_chirho(p_chirho, @3, $3)?;
            signature_decl_chirho(@$, SigChirho::SCCFunSigChirho($2, Some(placed_chirho(@3, label_chirho))))
        }
    | '{-# SPECIALISE' activation rule_foralls infixexp sigtypes_maybe '#-}'
        {
            let expression_chirho = expression_chirho(p_chirho, $4)?;
            let kind_chirho = (InlineSpecChirho::NoUserInlinePragChirho, RuleMatchInfoChirho::FunLikeChirho);
            let pragma_chirho = inline_pragma_chirho(kind_chirho, $2);
            let signature_chirho = specialise_chirho(p_chirho, pragma_chirho, $3, expression_chirho, placed_chirho(@5, $5))?;
            signature_decl_chirho(@$, signature_chirho)
        }
    | '{-# SPECIALISE_INLINE' activation rule_foralls infixexp sigtypes_maybe '#-}'
        {
            let expression_chirho = expression_chirho(p_chirho, $4)?;
            let pragma_chirho = inline_pragma_chirho(specialise_inline_chirho($1), $2);
            let signature_chirho = specialise_chirho(p_chirho, pragma_chirho, $3, expression_chirho, placed_chirho(@5, $5))?;
            signature_decl_chirho(@$, signature_chirho)
        }
    | '{-# SPECIALISE' 'instance' inst_type '#-}'
        { signature_decl_chirho(@$, SigChirho::SpecInstSigChirho($3)) }
    | '{-# MINIMAL' name_boolformula_opt '#-}'
        { signature_decl_chirho(@$, SigChirho::MinimalSigChirho($2)) }

sigtypes_maybe :: { Vec<LSigTypeChirho> }
    : '::' sigtypes1                { $2.into() }
    |                               { Vec::new() }

activation :: { Option<ActivationChirho> }
    : %shift                        { None }
    | explicit_activation           { Some($1) }

explicit_activation :: { ActivationChirho }
    : '[' INTEGER ']'
        { ActivationChirho::ActiveAfterChirho(phase_chirho(&$2.value_chirho)) }
    | '[' rule_activation_marker INTEGER ']'
        { ActivationChirho::ActiveBeforeChirho(phase_chirho(&$3.value_chirho)) }
