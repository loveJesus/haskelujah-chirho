// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Types and evidence in the words of `SolverOracleChirho.hs`.
//! workflow: next-pipeline-chirho/front-end-chirho/constraint-solver-chirho

use std::collections::HashMap;

use crate::checker_chirho::constraint_chirho::{
    EvBindChirho, EvExprChirho, EvLitChirho, EvTermChirho, EvVarChirho, TcEvBindsChirho,
};
use crate::checker_chirho::things_chirho::tc_split_dfun_ty_chirho;
use crate::checker_chirho::types_chirho::{
    TyLitChirho, TypeChirho, TypeNodeChirho, expand_type_synonyms_chirho,
    filter_out_invisible_types_chirho, is_constraint_kind_chirho, is_lifted_type_kind_chirho,
    is_many_ty_chirho, mk_ty_con_app_chirho, split_app_tys_chirho, split_for_all_ty_vars_chirho,
    split_ty_con_app_maybe_chirho,
};
use crate::checker_chirho::zonk_chirho::zonk_tc_type_chirho;

pub fn show_type_chirho(ty_chirho: TypeChirho) -> String {
    type_text_chirho(0, zonk_tc_type_chirho(ty_chirho))
}

fn string_chirho(codes_chirho: &[u32]) -> String {
    let text_chirho: String = codes_chirho
        .iter()
        .filter_map(|code_chirho| char::from_u32(*code_chirho))
        .collect();
    format!("{text_chirho:?}")
}

/// How tightly the context binds: 0 not at all, 1 the left of an arrow, 2 an argument.
fn type_text_chirho(level_chirho: u8, given_chirho: TypeChirho) -> String {
    let paren_chirho = |limit_chirho: u8, text_chirho: String| {
        if level_chirho > limit_chirho {
            format!("({text_chirho})")
        } else {
            text_chirho
        }
    };
    if is_lifted_type_kind_chirho(given_chirho) {
        return "Type".to_owned();
    }
    if is_constraint_kind_chirho(given_chirho) {
        return "Constraint".to_owned();
    }
    let ty_chirho = expand_type_synonyms_chirho(given_chirho);
    match ty_chirho.node_chirho() {
        TypeNodeChirho::TyVarTyChirho(var_chirho) if var_chirho.is_meta_ty_var_chirho() => {
            format!("?{}", type_text_chirho(2, var_chirho.kind_chirho()))
        }
        TypeNodeChirho::TyVarTyChirho(var_chirho) => var_chirho
            .name_chirho()
            .occ_chirho()
            .text_chirho
            .text_chirho()
            .to_owned(),
        TypeNodeChirho::LitTyChirho(literal_chirho) => match literal_chirho {
            TyLitChirho::NumTyLitChirho(number_chirho) => number_chirho.to_string(),
            TyLitChirho::StrTyLitChirho(text_chirho) => string_chirho(text_chirho),
            TyLitChirho::CharTyLitChirho(code_chirho) => {
                format!("{:?}", char::from_u32(code_chirho).unwrap())
            }
        },
        TypeNodeChirho::ForAllTyChirho(..) => {
            let (vars_chirho, body_chirho) = split_for_all_ty_vars_chirho(ty_chirho);
            let vars_chirho: Vec<&str> = vars_chirho
                .iter()
                .map(|var_chirho| {
                    var_chirho
                        .name_chirho()
                        .occ_chirho()
                        .text_chirho
                        .text_chirho()
                })
                .collect();
            paren_chirho(
                0,
                format!(
                    "forall {}. {}",
                    vars_chirho.join(" "),
                    type_text_chirho(0, body_chirho)
                ),
            )
        }
        TypeNodeChirho::FunTyChirho {
            ft_af_chirho,
            ft_mult_chirho,
            ft_arg_chirho,
            ft_res_chirho,
        } => {
            let arrow_chirho = if ft_af_chirho.is_invisible_chirho() {
                " => ".to_owned()
            } else if is_many_ty_chirho(ft_mult_chirho) {
                " -> ".to_owned()
            } else {
                format!(" %{} -> ", type_text_chirho(2, ft_mult_chirho))
            };
            paren_chirho(
                0,
                format!(
                    "{}{arrow_chirho}{}",
                    type_text_chirho(1, ft_arg_chirho),
                    type_text_chirho(0, ft_res_chirho)
                ),
            )
        }
        TypeNodeChirho::AppTyChirho(..) => {
            let (function_chirho, arguments_chirho) = split_app_tys_chirho(ty_chirho);
            let parts_chirho: Vec<String> = std::iter::once(&function_chirho)
                .chain(&arguments_chirho)
                .map(|part_chirho| type_text_chirho(2, *part_chirho))
                .collect();
            paren_chirho(1, parts_chirho.join(" "))
        }
        TypeNodeChirho::TyConAppChirho(..) => {
            let (con_chirho, all_chirho) =
                split_ty_con_app_maybe_chirho(ty_chirho).expect("an application");
            let arguments_chirho = filter_out_invisible_types_chirho(con_chirho, all_chirho);
            let name_chirho = con_chirho
                .name_chirho()
                .occ_chirho()
                .text_chirho
                .text_chirho()
                .to_owned();
            if let ("List", [element_chirho]) = (name_chirho.as_str(), &arguments_chirho[..]) {
                return format!("[{}]", type_text_chirho(0, *element_chirho));
            }
            if con_chirho.is_tuple_ty_con_chirho()
                && arguments_chirho.len() == con_chirho.ty_con_arity_chirho()
            {
                let parts_chirho: Vec<String> = arguments_chirho
                    .iter()
                    .map(|part_chirho| type_text_chirho(0, *part_chirho))
                    .collect();
                return format!("({})", parts_chirho.join(", "));
            }
            if arguments_chirho.is_empty() {
                return name_chirho;
            }
            let parts_chirho: Vec<String> = arguments_chirho
                .iter()
                .map(|part_chirho| type_text_chirho(2, *part_chirho))
                .collect();
            paren_chirho(1, format!("{name_chirho} {}", parts_chirho.join(" ")))
        }
    }
}

/// What the variables of evidence stand for.
#[derive(Clone, Default)]
pub struct BindingsChirho(HashMap<u32, EvTermChirho>);

impl BindingsChirho {
    pub fn new_chirho(known_chirho: &[TcEvBindsChirho]) -> Self {
        let mut bindings_chirho = Self::default();
        for binds_chirho in known_chirho {
            bindings_chirho.add_chirho(binds_chirho);
        }
        bindings_chirho
    }

    fn add_chirho(&mut self, binds_chirho: &TcEvBindsChirho) {
        let mut insert_one_chirho = |bind_chirho: &EvBindChirho| {
            self.0.insert(
                bind_chirho.eb_lhs_chirho.unique_chirho(),
                bind_chirho.eb_rhs_chirho.clone(),
            )
        };
        match binds_chirho {
            TcEvBindsChirho::EvBindsChirho(binds_chirho) => {
                binds_chirho.iter().for_each(|bind_chirho| {
                    insert_one_chirho(bind_chirho);
                })
            }
            TcEvBindsChirho::TcEvBindsChirho(var_chirho) => {
                var_chirho.with_binds_chirho(|binds_chirho| {
                    binds_chirho.iter_chirho().for_each(|bind_chirho| {
                        insert_one_chirho(bind_chirho);
                    });
                })
            }
        }
    }
}

/// A term with every bound variable replaced by what it stands for, and without types and
/// coercions.
pub fn show_evidence_chirho(
    bindings_chirho: &BindingsChirho,
    term_chirho: &EvTermChirho,
) -> String {
    term_text_chirho(bindings_chirho, &[], term_chirho)
}

fn term_text_chirho(
    bindings_chirho: &BindingsChirho,
    seen_chirho: &[u32],
    term_chirho: &EvTermChirho,
) -> String {
    match term_chirho {
        EvTermChirho::EvExprChirho(expr_chirho) => {
            expr_text_chirho(bindings_chirho, seen_chirho, expr_chirho)
        }
        EvTermChirho::EvTypeableChirho(ty_chirho, _) => {
            format!("typeable {}", show_type_chirho(*ty_chirho))
        }
        EvTermChirho::EvFunChirho(fun_chirho) => {
            let mut inner_chirho = bindings_chirho.clone();
            inner_chirho.add_chirho(&fun_chirho.et_binds_chirho);
            let givens_chirho: Vec<String> = fun_chirho
                .et_given_chirho
                .iter()
                .map(|given_chirho| given_text_chirho(*given_chirho))
                .collect();
            let body_chirho = expr_text_chirho(
                &inner_chirho,
                seen_chirho,
                &EvExprChirho::VarChirho(fun_chirho.et_body_chirho),
            );
            format!("\\{} -> {body_chirho}", givens_chirho.join(" "))
        }
    }
}

fn given_text_chirho(var_chirho: EvVarChirho) -> String {
    format!("<{}>", show_type_chirho(var_chirho.type_chirho()))
}

/// The head and the arguments that are neither types nor casts of either.
fn collect_args_chirho(term_chirho: &EvExprChirho) -> (&EvExprChirho, Vec<&EvExprChirho>) {
    let mut head_chirho = term_chirho;
    let mut arguments_chirho = Vec::new();
    loop {
        head_chirho = match head_chirho {
            EvExprChirho::AppChirho(function_chirho, argument_chirho) => {
                arguments_chirho.push(&**argument_chirho);
                function_chirho
            }
            EvExprChirho::TyAppChirho(inner_chirho, _)
            | EvExprChirho::CastChirho(inner_chirho, _)
            | EvExprChirho::TyLamChirho(_, inner_chirho) => inner_chirho,
            _ => {
                arguments_chirho.reverse();
                return (head_chirho, arguments_chirho);
            }
        }
    }
}

fn expr_text_chirho(
    bindings_chirho: &BindingsChirho,
    seen_chirho: &[u32],
    term_chirho: &EvExprChirho,
) -> String {
    let (head_chirho, arguments_chirho) = collect_args_chirho(term_chirho);
    let text_chirho = match head_chirho {
        EvExprChirho::VarChirho(var_chirho) => {
            if let Some(term_chirho) = bindings_chirho.0.get(&var_chirho.unique_chirho()) {
                if seen_chirho.contains(&var_chirho.unique_chirho()) {
                    return "again".to_owned();
                }
                let mut inside_chirho = seen_chirho.to_vec();
                inside_chirho.push(var_chirho.unique_chirho());
                term_text_chirho(bindings_chirho, &inside_chirho, term_chirho)
            } else if var_chirho.is_dfun_id_chirho() {
                let dfun_chirho = tc_split_dfun_ty_chirho(var_chirho.type_chirho());
                let head_chirho = mk_ty_con_app_chirho(
                    dfun_chirho.class_chirho.class_ty_con_chirho(),
                    dfun_chirho.args_chirho,
                );
                format!("{{{}}}", show_type_chirho(head_chirho))
            } else if var_chirho.name_chirho().is_external_chirho() {
                var_chirho
                    .name_chirho()
                    .occ_chirho()
                    .text_chirho
                    .text_chirho()
                    .to_owned()
            } else {
                given_text_chirho(*var_chirho)
            }
        }
        EvExprChirho::LitChirho(literal_chirho) => literal_text_chirho(literal_chirho),
        EvExprChirho::LamChirho(var_chirho, body_chirho) => {
            let body_chirho = expr_text_chirho(bindings_chirho, seen_chirho, body_chirho);
            format!("\\{} -> {body_chirho}", given_text_chirho(*var_chirho))
        }
        EvExprChirho::CoercionChirho(_) => "co".to_owned(),
        EvExprChirho::DelayedErrorChirho(..) => "deferred".to_owned(),
        EvExprChirho::UnsatisfiableChirho(given_chirho, ..) => {
            format!("unsatisfiable({})", given_text_chirho(*given_chirho))
        }
        EvExprChirho::AppChirho(..)
        | EvExprChirho::TyAppChirho(..)
        | EvExprChirho::CastChirho(..)
        | EvExprChirho::TyLamChirho(..) => {
            unreachable!("taken apart above")
        }
    };
    if arguments_chirho.is_empty() {
        return text_chirho;
    }
    let arguments_chirho: Vec<String> = arguments_chirho
        .into_iter()
        .map(|argument_chirho| expr_text_chirho(bindings_chirho, seen_chirho, argument_chirho))
        .collect();
    format!("{text_chirho}({})", arguments_chirho.join(", "))
}

fn literal_text_chirho(literal_chirho: &EvLitChirho) -> String {
    match literal_chirho {
        EvLitChirho::NaturalLitChirho(number_chirho) => format!("NS({number_chirho})"),
        EvLitChirho::StringLitChirho(text_chirho) => {
            format!("unpackCString#({})", string_chirho(text_chirho))
        }
        EvLitChirho::CharLitChirho(code_chirho) => {
            format!("C#({:?})", char::from_u32(*code_chirho).unwrap())
        }
        EvLitChirho::IntLitChirho(number_chirho) => format!("I#({number_chirho})"),
        EvLitChirho::WordLitChirho(number_chirho) => number_chirho.to_string(),
        EvLitChirho::SrcLocLitChirho(_) => "place".to_owned(),
    }
}
