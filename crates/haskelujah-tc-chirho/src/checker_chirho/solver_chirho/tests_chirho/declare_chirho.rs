// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! The declarations of `DeclsChirho.hs`, and what the imports bring in.
//! workflow: next-pipeline-chirho/front-end-chirho/constraint-solver-chirho

use std::cell::{OnceCell, RefCell};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use haskelujah_bootlib_chirho::interfaces_chirho::{AvailInfoChirho, LibraryInterfacesChirho};
use haskelujah_flags_chirho::extension_chirho::ExtensionSetChirho;
use haskelujah_span_chirho::SpanChirho;
use haskelujah_syntax_chirho::hs_chirho::{
    BooleanFormulaChirho, ModuleChirho, NameChirho, NameSpaceChirho, OccNameChirho,
    OverlapModeChirho, RoleChirho, SpecificityChirho, WarningTxtChirho, external_name_chirho,
};

use super::data_chirho::DataDeclChirho;
use super::elaborate_chirho::{ElaboratorChirho, NamesChirho, ScopeChirho};
use super::read_chirho::{ReaderChirho, TermChirho};
use crate::checker_chirho::constraint_chirho::WantedConstraintsChirho;
use crate::checker_chirho::environment_chirho::{
    ClsInstChirho, FamFlavorChirho, FamInstChirho, FamInstEnvChirho, InstEnvChirho,
    InstanceHeadChirho, OverlapFlagChirho, add_home_things_chirho, library_module_chirho,
    library_name_chirho, load_interface_chirho, lookup_class_chirho, lookup_ty_con_chirho,
    mk_branched_co_axiom_chirho, mk_co_ax_branch_chirho, mk_single_co_axiom_chirho,
};
use crate::checker_chirho::lazy_chirho::LazyChirho;
use crate::checker_chirho::monad_chirho::{
    MessagesChirho, TcGblEnvChirho, TcLclEnvChirho, TcMChirho, TcTopEnvChirho,
};
use crate::checker_chirho::things_chirho::builtin_chirho::{
    constraint_kind_chirho, lifted_type_kind_chirho,
};
use crate::checker_chirho::things_chirho::{
    ClassBodyChirho, ClassChirho, CoAxBranchChirho, FamTyConFlavChirho, IdChirho, IdDetailsChirho,
    InjectivityChirho, TyConBinderChirho, TyConChirho, TyConSignatureChirho, TyThingChirho,
    const_roles_chirho, mk_anon_ty_con_binders_chirho, mk_named_ty_con_binders_chirho,
};
use crate::checker_chirho::types_chirho::{
    ForAllTyFlagChirho, KindChirho, TyVarChirho, TypeChirho, get_ty_var_maybe_chirho,
    mk_invis_fun_tys_chirho, mk_spec_for_all_tys_chirho, mk_ty_var_ty_chirho,
    split_ty_con_app_maybe_chirho,
};
use crate::checker_chirho::zonk_chirho::{
    write_meta_ty_var_chirho, zonk_tc_type_chirho, zonk_tc_types_chirho,
};
use crate::rename_chirho::{GlobalRdrEnvChirho, HscSourceChirho, RnGblEnvChirho};

/// What every case finds around it.
pub struct WorldChirho {
    pub names_chirho: NamesChirho,
    /// The constructors and fields among them, as the renamer keeps them.
    scope_chirho: OnceCell<Rc<GlobalRdrEnvChirho>>,
    /// Whose orphan instances are seen.
    visible_chirho: HashSet<ModuleChirho>,
    instances_chirho: Vec<ClsInstChirho>,
    family_instances_chirho: Vec<FamInstChirho>,
}

fn home_chirho() -> ModuleChirho {
    ModuleChirho::new_chirho("main", "Main")
}

/// Where the declarations are.
fn declarer_chirho() -> ModuleChirho {
    ModuleChirho::new_chirho("main", "DeclsChirho")
}

/// The names that a module of the libraries exports, and the modules below it whose instances
/// belong to neither a class nor a type of theirs.
fn import_chirho(
    names_chirho: &mut NamesChirho,
    visible_chirho: &mut HashSet<ModuleChirho>,
    module_chirho: &str,
) {
    let library_chirho = LibraryInterfacesChirho::embedded_chirho();
    let id_chirho = library_chirho
        .interface_modules_chirho()
        .find(|id_chirho| {
            library_chirho.string_chirho(library_chirho.module_chirho(*id_chirho).name_chirho)
                == module_chirho
        })
        .unwrap_or_else(|| panic!("no library has {module_chirho}"));
    let interface_chirho =
        load_interface_chirho(library_module_chirho(id_chirho)).expect("its interface");
    visible_chirho.insert(library_module_chirho(id_chirho));
    // `loadOrphanModules`: their instances are known once they are read.
    let below_chirho = interface_chirho
        .dep_orphs_chirho
        .iter()
        .chain(&interface_chirho.dep_finsts_chirho);
    for module_chirho in below_chirho {
        let module_chirho = library_module_chirho(*module_chirho);
        load_interface_chirho(module_chirho).expect("an interface below");
        visible_chirho.insert(module_chirho);
    }
    for export_chirho in &interface_chirho.mi_exports_chirho {
        let pieces_chirho = match export_chirho {
            AvailInfoChirho::AvailChirho(name_chirho) => std::slice::from_ref(name_chirho),
            AvailInfoChirho::AvailTcChirho(_, pieces_chirho) => pieces_chirho,
        };
        for piece_chirho in pieces_chirho {
            let name_chirho = library_name_chirho(*piece_chirho);
            let occ_chirho = name_chirho.occ_chirho();
            let table_chirho = match occ_chirho.space_chirho {
                NameSpaceChirho::TcClsNameChirho => &mut names_chirho.types_chirho,
                _ => &mut names_chirho.values_chirho,
            };
            table_chirho.insert(occ_chirho.text_chirho.text_chirho().to_owned(), name_chirho);
        }
    }
}

/// Runs something with the checker's state set up around it.
pub fn with_checker_chirho<T>(
    world_chirho: &WorldChirho,
    extensions_chirho: ExtensionSetChirho,
    change_chirho: impl FnOnce(&mut TcTopEnvChirho),
    action_chirho: impl FnOnce(TcMChirho<'_>) -> T,
) -> (T, MessagesChirho) {
    let mut top_chirho = TcTopEnvChirho::new_chirho(extensions_chirho);
    change_chirho(&mut top_chirho);
    let mut local_chirho = InstEnvChirho::default();
    for instance_chirho in &world_chirho.instances_chirho {
        local_chirho.insert_chirho(*instance_chirho);
    }
    let mut families_chirho = FamInstEnvChirho::default();
    for instance_chirho in &world_chirho.family_instances_chirho {
        families_chirho.insert_chirho(*instance_chirho);
    }
    let mut rn_chirho = RnGblEnvChirho::new_chirho(HscSourceChirho::HsSrcFileChirho);
    rn_chirho.tcg_rdr_env_chirho = world_chirho
        .scope_chirho
        .get_or_init(|| Rc::new(world_chirho.names_chirho.scope_chirho()))
        .clone();
    let gbl_chirho = TcGblEnvChirho {
        tcg_inst_env_chirho: Rc::new(local_chirho),
        tcg_fam_inst_env_chirho: Rc::new(families_chirho),
        tcg_visible_chirho: Rc::new(world_chirho.visible_chirho.clone()),
        ..TcGblEnvChirho::new_chirho(home_chirho(), rn_chirho)
    };
    let lie_chirho = RefCell::new(WantedConstraintsChirho::default());
    let errs_chirho = RefCell::new(MessagesChirho::default());
    let lcl_chirho = TcLclEnvChirho::new_chirho(&lie_chirho, &errs_chirho);
    let result_chirho = action_chirho(TcMChirho::new_chirho(&top_chirho, &gbl_chirho, &lcl_chirho));
    drop(lcl_chirho);
    (result_chirho, errs_chirho.into_inner())
}

/// Elaborates with these names alone: a declaration does not depend on instances.
pub fn with_names_chirho<T>(
    names_chirho: &NamesChirho,
    action_chirho: impl FnOnce(TcMChirho<'_>) -> T,
) -> T {
    let world_chirho = WorldChirho {
        names_chirho: names_chirho.clone(),
        scope_chirho: OnceCell::from(Rc::default()),
        visible_chirho: HashSet::default(),
        instances_chirho: Vec::new(),
        family_instances_chirho: Vec::new(),
    };
    let (result_chirho, messages_chirho) = with_checker_chirho(
        &world_chirho,
        ExtensionSetChirho::default(),
        |_| (),
        action_chirho,
    );
    assert!(
        !messages_chirho.has_errors_chirho(),
        "an error in a declaration"
    );
    result_chirho
}

fn plain_var_chirho(text_chirho: &str, kind_chirho: KindChirho) -> TyVarChirho {
    TyVarChirho::new_chirho(
        NameChirho::internal_chirho(
            OccNameChirho::tv_chirho(text_chirho),
            SpanChirho::DUMMY_CHIRHO,
        ),
        kind_chirho,
    )
}

/// Elaborates types over the free variables of the terms, whose kinds are found on the way.
fn over_free_vars_chirho<T>(
    names_chirho: &NamesChirho,
    terms_chirho: &[&TermChirho],
    action_chirho: impl Fn(ElaboratorChirho<'_, '_>) -> Vec<TypeChirho>,
    make_chirho: impl FnOnce(Vec<TyVarChirho>, Vec<TypeChirho>) -> T,
) -> T {
    let mut texts_chirho: Vec<String> = Vec::new();
    for text_chirho in terms_chirho
        .iter()
        .flat_map(|term_chirho| term_chirho.free_vars_chirho())
    {
        if !texts_chirho.contains(&text_chirho) {
            texts_chirho.push(text_chirho);
        }
    }
    with_names_chirho(names_chirho, |tc_chirho| {
        let scope_chirho: ScopeChirho = texts_chirho
            .iter()
            .map(|text_chirho| {
                let var_chirho =
                    tc_chirho.new_flexi_ty_var_chirho(tc_chirho.new_meta_kind_var_chirho());
                (text_chirho.clone(), var_chirho)
            })
            .collect();
        let types_chirho = action_chirho(ElaboratorChirho {
            tc_chirho,
            names_chirho,
            scope_chirho: &scope_chirho,
        });
        let vars_chirho = scope_chirho
            .iter()
            .map(|(text_chirho, meta_chirho)| {
                if let Some(kind_var_chirho) =
                    get_ty_var_maybe_chirho(zonk_tc_type_chirho(meta_chirho.kind_chirho()))
                    && kind_var_chirho.is_meta_ty_var_chirho()
                {
                    write_meta_ty_var_chirho(kind_var_chirho, lifted_type_kind_chirho());
                }
                let var_chirho =
                    plain_var_chirho(text_chirho, zonk_tc_type_chirho(meta_chirho.kind_chirho()));
                write_meta_ty_var_chirho(*meta_chirho, mk_ty_var_ty_chirho(var_chirho));
                var_chirho
            })
            .collect();
        make_chirho(vars_chirho, zonk_tc_types_chirho(&types_chirho))
    })
}

/// The context, if there is one, and the rest.
fn split_context_chirho(term_chirho: TermChirho) -> (Vec<TermChirho>, TermChirho) {
    match term_chirho {
        TermChirho::ContextChirho(context_chirho, body_chirho) => (context_chirho, *body_chirho),
        other_chirho => (Vec::new(), other_chirho),
    }
}

/// The variables a declaration binds, those its kinds mention first.
pub fn header_chirho(
    names_chirho: &NamesChirho,
    binders_chirho: &[&TermChirho],
) -> (Vec<TyConBinderChirho>, ScopeChirho) {
    let mut scope_chirho = ScopeChirho::new();
    let mut kind_vars_chirho = Vec::new();
    for binder_chirho in binders_chirho {
        for text_chirho in binder_chirho
            .binder_chirho()
            .1
            .iter()
            .flat_map(|kind_chirho| kind_chirho.free_vars_chirho())
        {
            let var_chirho = plain_var_chirho(&text_chirho, lifted_type_kind_chirho());
            scope_chirho.push((text_chirho, var_chirho));
            kind_vars_chirho.push(var_chirho);
        }
    }
    let mut vars_chirho = Vec::new();
    for binder_chirho in binders_chirho {
        let (text_chirho, kind_chirho) = binder_chirho.binder_chirho();
        let kind_chirho = kind_chirho.map_or_else(lifted_type_kind_chirho, |kind_chirho| {
            with_names_chirho(names_chirho, |tc_chirho| {
                let elaborator_chirho = ElaboratorChirho {
                    tc_chirho,
                    names_chirho,
                    scope_chirho: &scope_chirho,
                };
                zonk_tc_type_chirho(
                    elaborator_chirho.check_chirho(kind_chirho, lifted_type_kind_chirho()),
                )
            })
        });
        let var_chirho = plain_var_chirho(text_chirho, kind_chirho);
        scope_chirho.push((text_chirho.to_owned(), var_chirho));
        vars_chirho.push(var_chirho);
    }
    let mut all_chirho = mk_named_ty_con_binders_chirho(
        ForAllTyFlagChirho::InvisibleChirho(SpecificityChirho::SpecifiedChirho),
        &kind_vars_chirho,
    );
    all_chirho.extend(mk_anon_ty_con_binders_chirho(&vars_chirho));
    (all_chirho, scope_chirho)
}

impl WorldChirho {
    /// Reads the declarations; their names join those imported.
    pub fn new_chirho(imports_chirho: &[&str], declarations_chirho: &str) -> Self {
        let mut names_chirho = NamesChirho::default();
        let mut visible_chirho = HashSet::from([home_chirho(), declarer_chirho()]);
        for module_chirho in imports_chirho
            .iter()
            .filter(|module_chirho| **module_chirho != "DeclsChirho")
        {
            import_chirho(&mut names_chirho, &mut visible_chirho, module_chirho);
        }
        let lines_chirho: Vec<&str> = declarations_chirho
            .lines()
            .filter(|line_chirho| {
                ["class ", "instance ", "type ", "data ", "newtype "]
                    .iter()
                    .any(|start_chirho| line_chirho.starts_with(start_chirho))
            })
            .collect();
        for line_chirho in &lines_chirho {
            if let Some(name_chirho) = declared_name_chirho(line_chirho) {
                let global_chirho = external_name_chirho(
                    declarer_chirho(),
                    OccNameChirho::tc_chirho(name_chirho.as_str()),
                );
                names_chirho.types_chirho.insert(name_chirho, global_chirho);
            }
            if line_chirho.starts_with("data ") || line_chirho.starts_with("newtype ") {
                names_chirho.values_chirho.extend(
                    DataDeclChirho::read_chirho(line_chirho).value_names_chirho(declarer_chirho()),
                );
            }
        }
        let mut world_chirho = Self {
            names_chirho,
            scope_chirho: OnceCell::new(),
            visible_chirho,
            instances_chirho: Vec::new(),
            family_instances_chirho: Vec::new(),
        };
        let role_lines_chirho = lines_chirho
            .iter()
            .filter_map(|line_chirho| line_chirho.strip_prefix("type role "))
            .map(declared_roles_chirho)
            .collect();
        let lines_chirho = lines_chirho
            .into_iter()
            .filter(|line_chirho| !line_chirho.starts_with("type role "));
        for line_chirho in lines_chirho {
            world_chirho.declare_chirho(line_chirho, &role_lines_chirho);
        }
        world_chirho
    }

    fn declare_chirho(&mut self, line_chirho: &str, roles_chirho: &HashMap<&str, Vec<RoleChirho>>) {
        let mut reader_chirho = ReaderChirho::new_chirho(line_chirho);
        let names_chirho = &self.names_chirho;
        if line_chirho.starts_with("data ") || line_chirho.starts_with("newtype ") {
            let decl_chirho = DataDeclChirho::read_chirho(line_chirho);
            let own_roles_chirho = roles_chirho.get(&*decl_chirho.name_chirho).cloned();
            add_home_things_chirho(decl_chirho.declare_chirho(names_chirho, own_roles_chirho));
            return;
        }
        if reader_chirho.accept_chirho("class") {
            let class_chirho = declare_class_chirho(names_chirho, &mut reader_chirho);
            add_home_things_chirho([TyThingChirho::ATyConChirho(
                class_chirho.class_ty_con_chirho(),
            )]);
        } else if reader_chirho.accept_chirho("instance") {
            let mode_chirho = if line_chirho.contains("OVERLAPPABLE") {
                OverlapModeChirho::OverlappableChirho
            } else if line_chirho.contains("INCOHERENT") {
                OverlapModeChirho::IncoherentChirho
            } else {
                OverlapModeChirho::NoOverlapChirho
            };
            let number_chirho = self.instances_chirho.len();
            // The pragma is a comment to the reader of types.
            let text_chirho = line_chirho.rsplit_once("#-}").map_or(
                line_chirho.trim_start_matches("instance"),
                |(_, text_chirho)| text_chirho,
            );
            let instance_chirho = declare_instance_chirho(
                names_chirho,
                TermChirho::read_chirho(text_chirho),
                (mode_chirho, line_chirho.contains("DEPRECATED")),
                number_chirho,
            );
            self.instances_chirho.push(instance_chirho);
        } else {
            reader_chirho.accept_chirho("type");
            if reader_chirho.accept_chirho("family") {
                let family_chirho = declare_family_chirho(names_chirho, &mut reader_chirho);
                add_home_things_chirho([TyThingChirho::ATyConChirho(family_chirho)]);
            } else {
                reader_chirho.accept_chirho("instance");
                let number_chirho = self.family_instances_chirho.len();
                let (family_chirho, branch_chirho) =
                    equation_chirho(names_chirho, &mut reader_chirho);
                let name_chirho = external_name_chirho(
                    declarer_chirho(),
                    OccNameChirho::tc_chirho(&*format!("R:{number_chirho}")),
                );
                let axiom_chirho = mk_single_co_axiom_chirho(
                    RoleChirho::NominalChirho,
                    name_chirho,
                    (&branch_chirho.cab_tvs_chirho, &[]),
                    (family_chirho, &branch_chirho.cab_lhs_chirho),
                    branch_chirho.cab_rhs_chirho,
                );
                let instance_chirho =
                    FamInstChirho::local_chirho(FamFlavorChirho::SynFamilyInstChirho, axiom_chirho);
                self.family_instances_chirho.push(instance_chirho);
            }
        }
    }
}

/// `type role`: whose roles, and which.
fn declared_roles_chirho(line_chirho: &str) -> (&str, Vec<RoleChirho>) {
    let mut words_chirho = line_chirho.split_whitespace();
    let name_chirho = words_chirho.next().expect("whose roles they are");
    let roles_chirho = words_chirho
        .map(|word_chirho| match word_chirho {
            "nominal" => RoleChirho::NominalChirho,
            "representational" => RoleChirho::RepresentationalChirho,
            "phantom" => RoleChirho::PhantomChirho,
            _ => panic!("{word_chirho} is no role"),
        })
        .collect();
    (name_chirho, roles_chirho)
}

/// The name of the class, family or data type that a line declares.
fn declared_name_chirho(line_chirho: &str) -> Option<String> {
    if line_chirho.starts_with("data ") || line_chirho.starts_with("newtype ") {
        return Some(DataDeclChirho::read_chirho(line_chirho).name_chirho);
    }
    let mut reader_chirho = ReaderChirho::new_chirho(line_chirho);
    if reader_chirho.accept_chirho("class") {
        let (_, head_chirho) = split_context_chirho(reader_chirho.term_chirho());
        match head_chirho.split_chirho().0 {
            TermChirho::NameChirho(name_chirho) => Some(name_chirho.clone()),
            _ => None,
        }
    } else {
        (reader_chirho.accept_chirho("type") && reader_chirho.accept_chirho("family"))
            .then(|| reader_chirho.word_chirho())
    }
}

fn declare_class_chirho(
    names_chirho: &NamesChirho,
    reader_chirho: &mut ReaderChirho,
) -> ClassChirho {
    let (context_chirho, head_chirho) = split_context_chirho(reader_chirho.term_chirho());
    let (name_chirho, binders_chirho) = head_chirho.split_chirho();
    let TermChirho::NameChirho(name_chirho) = name_chirho else {
        panic!("a class has a name, not {name_chirho:?}");
    };
    let (binders_chirho, scope_chirho) = header_chirho(names_chirho, &binders_chirho);
    let mut fun_deps_chirho = Vec::new();
    if reader_chirho.accept_chirho("|") {
        let var_of_chirho = |text_chirho: String| {
            scope_chirho
                .iter()
                .find_map(|(name_chirho, var_chirho)| {
                    (*name_chirho == text_chirho).then_some(*var_chirho)
                })
                .expect("a variable of the class")
        };
        loop {
            let mut from_chirho = Vec::new();
            while !reader_chirho.accept_chirho("->") {
                from_chirho.push(var_of_chirho(reader_chirho.word_chirho()));
            }
            let mut to_chirho = Vec::new();
            let has_more_chirho = loop {
                if reader_chirho.is_done_chirho() {
                    break false;
                }
                if reader_chirho.accept_chirho(",") {
                    break true;
                }
                to_chirho.push(var_of_chirho(reader_chirho.word_chirho()));
            };
            fun_deps_chirho.push((from_chirho, to_chirho));
            if !has_more_chirho {
                break;
            }
        }
    }
    let roles_chirho = const_roles_chirho(&binders_chirho, RoleChirho::NominalChirho);
    let names_chirho = names_chirho.clone();
    ClassChirho::build_chirho(
        names_chirho.types_chirho[name_chirho],
        LazyChirho::ready_chirho((binders_chirho, roles_chirho)),
        move |_| fun_deps_chirho,
        move |class_chirho| {
            let count_chirho = context_chirho.len();
            ClassBodyChirho::ConcreteClassChirho {
                cls_sc_sel_ids_chirho: class_chirho.mk_super_dict_sel_ids_chirho(count_chirho),
                cls_sc_theta_chirho: LazyChirho::new_chirho(move || {
                    with_names_chirho(&names_chirho, |tc_chirho| {
                        let elaborator_chirho = ElaboratorChirho {
                            tc_chirho,
                            names_chirho: &names_chirho,
                            scope_chirho: &scope_chirho,
                        };
                        let theta_chirho: Vec<TypeChirho> = context_chirho
                            .iter()
                            .map(|pred_chirho| {
                                elaborator_chirho
                                    .check_chirho(pred_chirho, constraint_kind_chirho())
                            })
                            .collect();
                        zonk_tc_types_chirho(&theta_chirho)
                    })
                }),
                cls_ats_chirho: Vec::new(),
                cls_ops_chirho: Vec::new(),
                cls_min_def_chirho: BooleanFormulaChirho::AndChirho(Vec::new()),
                is_unary_chirho: count_chirho == 1,
            }
        },
    )
}

fn declare_instance_chirho(
    names_chirho: &NamesChirho,
    term_chirho: TermChirho,
    (mode_chirho, is_deprecated_chirho): (OverlapModeChirho, bool),
    number_chirho: usize,
) -> ClsInstChirho {
    let (context_chirho, head_chirho) = split_context_chirho(term_chirho);
    let terms_chirho: Vec<&TermChirho> = std::iter::once(&head_chirho)
        .chain(&context_chirho)
        .collect();
    over_free_vars_chirho(
        names_chirho,
        &terms_chirho,
        |elaborator_chirho| {
            terms_chirho
                .iter()
                .map(|term_chirho| {
                    elaborator_chirho.check_chirho(term_chirho, constraint_kind_chirho())
                })
                .collect()
        },
        |vars_chirho, preds_chirho| {
            let (con_chirho, types_chirho) =
                split_ty_con_app_maybe_chirho(preds_chirho[0]).expect("an instance's head");
            let class_chirho =
                lookup_class_chirho(con_chirho.name_chirho()).expect("an instance's class");
            let name_chirho = external_name_chirho(
                declarer_chirho(),
                OccNameChirho::var_chirho(&*format!("$f{number_chirho}")),
            );
            let ty_chirho = mk_spec_for_all_tys_chirho(
                &vars_chirho,
                mk_invis_fun_tys_chirho(&preds_chirho[1..], preds_chirho[0]),
            );
            ClsInstChirho::local_chirho(
                IdChirho::new_global_chirho(
                    name_chirho,
                    LazyChirho::ready_chirho(IdDetailsChirho::DFunIdChirho),
                    LazyChirho::ready_chirho(ty_chirho),
                ),
                OverlapFlagChirho {
                    overlap_mode_chirho: mode_chirho,
                    is_safe_overlap_chirho: false,
                },
                InstanceHeadChirho {
                    vars_chirho,
                    class_chirho,
                    types_chirho: types_chirho.to_vec(),
                },
                is_deprecated_chirho.then(|| WarningTxtChirho::DeprecatedTxtChirho(Vec::new())),
            )
        },
    )
}

fn equation_chirho(
    names_chirho: &NamesChirho,
    reader_chirho: &mut ReaderChirho,
) -> (TyConChirho, CoAxBranchChirho) {
    let left_chirho = reader_chirho.term_chirho();
    assert!(
        reader_chirho.accept_chirho("="),
        "an equation has two sides"
    );
    let right_chirho = reader_chirho.term_chirho();
    branch_chirho(names_chirho, &left_chirho, &right_chirho)
}

/// A family, and one of its equations.
fn branch_chirho(
    names_chirho: &NamesChirho,
    left_chirho: &TermChirho,
    right_chirho: &TermChirho,
) -> (TyConChirho, CoAxBranchChirho) {
    over_free_vars_chirho(
        names_chirho,
        &[left_chirho, right_chirho],
        |elaborator_chirho| {
            let kind_chirho = elaborator_chirho.tc_chirho.new_meta_kind_var_chirho();
            vec![
                elaborator_chirho.check_chirho(left_chirho, kind_chirho),
                elaborator_chirho.check_chirho(right_chirho, kind_chirho),
            ]
        },
        |vars_chirho, sides_chirho| {
            let (family_chirho, args_chirho) =
                split_ty_con_app_maybe_chirho(sides_chirho[0]).expect("a family");
            let roles_chirho = vec![RoleChirho::NominalChirho; vars_chirho.len()];
            let branch_chirho = mk_co_ax_branch_chirho(
                &vars_chirho,
                &[],
                args_chirho,
                sides_chirho[1],
                roles_chirho,
                SpanChirho::DUMMY_CHIRHO,
            );
            (family_chirho, branch_chirho)
        },
    )
}

fn declare_family_chirho(
    names_chirho: &NamesChirho,
    reader_chirho: &mut ReaderChirho,
) -> TyConChirho {
    let head_chirho = reader_chirho.term_chirho();
    let (name_chirho, binders_chirho) = head_chirho.split_chirho();
    let TermChirho::NameChirho(name_chirho) = name_chirho else {
        panic!("a family has a name, not {name_chirho:?}");
    };
    let (binders_chirho, scope_chirho) = header_chirho(names_chirho, &binders_chirho);
    let res_kind_chirho = if reader_chirho.accept_chirho("::") {
        let kind_chirho = reader_chirho.term_chirho();
        with_names_chirho(names_chirho, |tc_chirho| {
            let elaborator_chirho = ElaboratorChirho {
                tc_chirho,
                names_chirho,
                scope_chirho: &scope_chirho,
            };
            zonk_tc_type_chirho(
                elaborator_chirho.check_chirho(&kind_chirho, lifted_type_kind_chirho()),
            )
        })
    } else {
        lifted_type_kind_chirho()
    };
    let mut res_var_chirho = None;
    let mut injectivity_chirho = InjectivityChirho::NotInjectiveChirho;
    let mut has_equations_chirho = false;
    if reader_chirho.accept_chirho("=") {
        res_var_chirho = Some(NameChirho::internal_chirho(
            OccNameChirho::tv_chirho(&*reader_chirho.word_chirho()),
            SpanChirho::DUMMY_CHIRHO,
        ));
        assert!(
            reader_chirho.accept_chirho("|"),
            "what the result determines"
        );
        reader_chirho.word_chirho();
        assert!(
            reader_chirho.accept_chirho("->"),
            "what the result determines"
        );
        while !reader_chirho.is_done_chirho() && !has_equations_chirho {
            if reader_chirho.accept_chirho("where") {
                has_equations_chirho = true;
            } else {
                reader_chirho.word_chirho();
            }
        }
        injectivity_chirho = InjectivityChirho::InjectiveChirho(vec![true; binders_chirho.len()]);
    }
    let global_chirho = names_chirho.types_chirho[name_chirho];
    let mut flavour_chirho = FamTyConFlavChirho::OpenSynFamilyTyConChirho;
    if has_equations_chirho || reader_chirho.accept_chirho("where") {
        assert!(reader_chirho.accept_chirho("{"), "equations");
        let mut equations_chirho = Vec::new();
        while !reader_chirho.accept_chirho("}") {
            let left_chirho = reader_chirho.term_chirho();
            assert!(
                reader_chirho.accept_chirho("="),
                "an equation has two sides"
            );
            equations_chirho.push((left_chirho, reader_chirho.term_chirho()));
            reader_chirho.accept_chirho(";");
        }
        let names_chirho = names_chirho.clone();
        flavour_chirho =
            FamTyConFlavChirho::ClosedSynFamilyTyConChirho(LazyChirho::new_chirho(move || {
                let family_chirho = lookup_ty_con_chirho(global_chirho).expect("the family itself");
                let branches_chirho = equations_chirho
                    .iter()
                    .map(|(left_chirho, right_chirho)| {
                        branch_chirho(&names_chirho, left_chirho, right_chirho).1
                    })
                    .collect();
                let name_chirho = external_name_chirho(
                    declarer_chirho(),
                    OccNameChirho::tc_chirho(&*format!(
                        "D:{}",
                        global_chirho.occ_chirho().text_chirho
                    )),
                );
                Some(mk_branched_co_axiom_chirho(
                    name_chirho,
                    family_chirho,
                    branches_chirho,
                ))
            }));
    }
    let roles_chirho = const_roles_chirho(&binders_chirho, RoleChirho::NominalChirho);
    TyConChirho::new_family_chirho(
        global_chirho,
        LazyChirho::ready_chirho(TyConSignatureChirho::new_chirho(
            binders_chirho,
            res_kind_chirho,
            roles_chirho,
        )),
        res_var_chirho,
        flavour_chirho,
        None,
        injectivity_chirho,
    )
}
