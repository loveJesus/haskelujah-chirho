// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Class instances and how one is chosen: `compiler/GHC/Core/InstEnv.hs`, whose Note
//! [Rules for instance lookup] says why.
//! workflow: next-pipeline-chirho/front-end-chirho/checker-things-chirho

use std::collections::HashSet;
use std::fmt;

use haskelujah_syntax_chirho::hs_chirho::{
    ModuleChirho, NameChirho, OccNameChirho, OverlapModeChirho, WarningTxtChirho,
};

use super::global_chirho::with_library_instances_chirho;
use super::rough_map_chirho::{
    RoughLookupChirho, RoughMapChirho, RoughMatchLookupTcChirho, RoughMatchTcChirho,
    instance_cant_match_chirho, rough_match_tcs_chirho, rough_match_tcs_lookup_chirho,
};
use super::unify_chirho::{
    MaybeApartReasonChirho, UnifyResultChirho, always_bind_fam_chirho, tc_match_tys_chirho,
    tc_unify_tys_fg_chirho,
};
use crate::checker_chirho::lazy_chirho::LazyChirho;
use crate::checker_chirho::things_chirho::{
    ClassChirho, IdChirho, TyConChirho, tc_split_dfun_ty_chirho,
};
use crate::checker_chirho::types_chirho::{TyVarChirho, TypeChirho, ty_cons_of_type_chirho};

/// `OverlapFlag`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct OverlapFlagChirho {
    pub overlap_mode_chirho: OverlapModeChirho,
    /// Declared in a module compiled as `Safe`.
    pub is_safe_overlap_chirho: bool,
}

/// `instanceHead`: the instance is `forall tvs. cls tys`, under a context.
#[derive(Clone, Debug)]
pub struct InstanceHeadChirho {
    pub vars_chirho: Vec<TyVarChirho>,
    pub class_chirho: ClassChirho,
    pub types_chirho: Vec<TypeChirho>,
}

struct ClsInstDataChirho {
    class_name_chirho: NameChirho,
    /// The class, and then the head of each argument.
    rough_chirho: Vec<RoughMatchTcChirho>,
    dfun_name_chirho: NameChirho,
    dfun_chirho: LazyChirho<IdChirho>,
    head_chirho: LazyChirho<InstanceHeadChirho>,
    flag_chirho: OverlapFlagChirho,
    /// `is_orphan`: a name of the instance's own module that its head mentions. An orphan
    /// has none.
    anchor_chirho: Option<OccNameChirho>,
    warning_chirho: Option<WarningTxtChirho>,
}

/// `ClsInst`. Its type variables are its own: no type that is looked up mentions them.
#[derive(Clone, Copy)]
pub struct ClsInstChirho(&'static ClsInstDataChirho);

impl fmt::Debug for ClsInstChirho {
    fn fmt(&self, f_chirho: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.dfun_name_chirho.fmt(f_chirho)
    }
}

impl ClsInstChirho {
    /// `mkImportedClsInst`: the head comes from the dictionary function's type when
    /// somebody looks at it.
    pub(super) fn imported_chirho(
        class_name_chirho: NameChirho,
        rough_chirho: Vec<RoughMatchTcChirho>,
        dfun_name_chirho: NameChirho,
        dfun_chirho: LazyChirho<IdChirho>,
        flag_chirho: OverlapFlagChirho,
        anchor_chirho: Option<OccNameChirho>,
        warning_chirho: Option<WarningTxtChirho>,
    ) -> Self {
        let instance_chirho = Self(Box::leak(Box::new(ClsInstDataChirho {
            class_name_chirho,
            rough_chirho: with_class_chirho(class_name_chirho, rough_chirho),
            dfun_name_chirho,
            dfun_chirho,
            head_chirho: LazyChirho::hole_chirho(),
            flag_chirho,
            anchor_chirho,
            warning_chirho,
        })));
        instance_chirho.0.head_chirho.defer_chirho(move || {
            let split_chirho = tc_split_dfun_ty_chirho(instance_chirho.dfun_chirho().type_chirho());
            InstanceHeadChirho {
                vars_chirho: split_chirho.vars_chirho,
                class_chirho: split_chirho.class_chirho,
                types_chirho: split_chirho.args_chirho.to_vec(),
            }
        });
        instance_chirho
    }

    /// `mkLocalClsInst`: the type variables must be fresh ones.
    ///
    /// # Panics
    ///
    /// If the dictionary function's name is not one other modules can see.
    pub fn local_chirho(
        dfun_chirho: IdChirho,
        flag_chirho: OverlapFlagChirho,
        head_chirho: InstanceHeadChirho,
        warning_chirho: Option<WarningTxtChirho>,
    ) -> Self {
        let class_chirho = head_chirho.class_chirho;
        let module_chirho = dfun_chirho
            .name_chirho()
            .module_chirho()
            .expect("an instance has a global name");
        Self(Box::leak(Box::new(ClsInstDataChirho {
            class_name_chirho: class_chirho.name_chirho(),
            rough_chirho: with_class_chirho(
                class_chirho.name_chirho(),
                rough_match_tcs_chirho(&head_chirho.types_chirho),
            ),
            dfun_name_chirho: dfun_chirho.name_chirho(),
            dfun_chirho: LazyChirho::ready_chirho(dfun_chirho),
            flag_chirho,
            anchor_chirho: instance_anchor_chirho(module_chirho, &head_chirho),
            warning_chirho,
            head_chirho: LazyChirho::ready_chirho(head_chirho),
        })))
    }

    /// The name of its dictionary function, which is the instance's own.
    pub fn name_chirho(self) -> NameChirho {
        self.0.dfun_name_chirho
    }

    pub fn class_name_chirho(self) -> NameChirho {
        self.0.class_name_chirho
    }

    /// `instanceDFunId`.
    pub fn dfun_chirho(self) -> IdChirho {
        *self.0.dfun_chirho
    }

    /// `instanceHead`.
    pub fn head_chirho(self) -> &'static InstanceHeadChirho {
        &self.0.head_chirho
    }

    pub fn flag_chirho(self) -> OverlapFlagChirho {
        self.0.flag_chirho
    }

    /// `instanceWarning`.
    pub fn warning_chirho(self) -> Option<&'static WarningTxtChirho> {
        self.0.warning_chirho.as_ref()
    }

    /// `isOrphan (is_orphan ..)`.
    pub fn is_orphan_chirho(self) -> bool {
        self.0.anchor_chirho.is_none()
    }

    pub fn is_overlappable_chirho(self) -> bool {
        matches!(
            self.0.flag_chirho.overlap_mode_chirho,
            OverlapModeChirho::OverlappableChirho
                | OverlapModeChirho::OverlapsChirho
                | OverlapModeChirho::IncoherentChirho
                | OverlapModeChirho::NonCanonicalChirho
        )
    }

    pub fn is_overlapping_chirho(self) -> bool {
        matches!(
            self.0.flag_chirho.overlap_mode_chirho,
            OverlapModeChirho::OverlappingChirho
                | OverlapModeChirho::OverlapsChirho
                | OverlapModeChirho::IncoherentChirho
                | OverlapModeChirho::NonCanonicalChirho
        )
    }

    pub fn is_incoherent_chirho(self) -> bool {
        matches!(
            self.0.flag_chirho.overlap_mode_chirho,
            OverlapModeChirho::IncoherentChirho | OverlapModeChirho::NonCanonicalChirho
        )
    }

    pub fn is_non_canonical_chirho(self) -> bool {
        self.0.flag_chirho.overlap_mode_chirho == OverlapModeChirho::NonCanonicalChirho
    }

    /// `instIsVisible`: an orphan only is where its module is imported, however far away.
    pub fn is_visible_chirho(self, visible_chirho: &HashSet<ModuleChirho>) -> bool {
        !self.is_orphan_chirho()
            || self
                .0
                .dfun_name_chirho
                .module_chirho()
                .is_none_or(|module_chirho| visible_chirho.contains(&module_chirho))
    }

    /// The same place in the environment, and an orphan where the other is one.
    #[cfg(test)]
    pub(super) fn same_facts_chirho(self, other_chirho: Self) -> bool {
        self.0.rough_chirho == other_chirho.0.rough_chirho
            && self.0.anchor_chirho == other_chirho.0.anchor_chirho
    }

    /// `identicalClsInstHead`: the heads are the same but for their variables' names.
    pub fn identical_head_chirho(self, other_chirho: Self) -> bool {
        let types_chirho = |instance_chirho: Self| &instance_chirho.head_chirho().types_chirho[..];
        !instance_cant_match_chirho(&self.0.rough_chirho, &other_chirho.0.rough_chirho)
            && tc_match_tys_chirho(types_chirho(self), types_chirho(other_chirho)).is_some()
            && tc_match_tys_chirho(types_chirho(other_chirho), types_chirho(self)).is_some()
    }

    /// `more_specific_than`.
    fn more_specific_than_chirho(self, other_chirho: Self) -> bool {
        tc_match_tys_chirho(
            &other_chirho.head_chirho().types_chirho,
            &self.head_chirho().types_chirho,
        )
        .is_some()
    }

    /// `overrides`: more specific than the other, and one of the two says that is meant.
    fn overrides_chirho(self, other_chirho: Self) -> bool {
        (self.is_overlapping_chirho() || other_chirho.is_overlappable_chirho())
            && self.more_specific_than_chirho(other_chirho)
            && !other_chirho.more_specific_than_chirho(self)
    }
}

fn with_class_chirho(
    class_chirho: NameChirho,
    mut rough_chirho: Vec<RoughMatchTcChirho>,
) -> Vec<RoughMatchTcChirho> {
    rough_chirho.insert(0, RoughMatchTcChirho::KnownTcChirho(class_chirho));
    rough_chirho
}

/// `orphNamesOfType`.
pub(super) fn orph_names_of_type_chirho(
    type_chirho: TypeChirho,
) -> impl Iterator<Item = NameChirho> {
    ty_cons_of_type_chirho(type_chirho)
        .into_iter()
        .map(TyConChirho::name_chirho)
}

/// `chooseOrphanAnchor`: the first of the module's own names.
pub(super) fn choose_orphan_anchor_chirho(
    module_chirho: ModuleChirho,
    names_chirho: impl IntoIterator<Item = NameChirho>,
) -> Option<OccNameChirho> {
    names_chirho
        .into_iter()
        .filter(|name_chirho| {
            name_chirho
                .module_chirho()
                .is_none_or(|other_chirho| other_chirho == module_chirho)
        })
        .map(NameChirho::occ_chirho)
        .min_by_key(|occ_chirho| occ_chirho.text_chirho.text_chirho())
}

/// The part of `mkLocalClsInst` that says whether the instance is an orphan: with
/// functional dependencies, each needs a name of this module among the arguments it does
/// not decide.
fn instance_anchor_chirho(
    module_chirho: ModuleChirho,
    head_chirho: &InstanceHeadChirho,
) -> Option<OccNameChirho> {
    let class_chirho = head_chirho.class_chirho;
    if let Some(anchor_chirho) =
        choose_orphan_anchor_chirho(module_chirho, [class_chirho.name_chirho()])
    {
        return Some(anchor_chirho);
    }
    let choose_chirho = |decided_chirho: &[TyVarChirho]| {
        choose_orphan_anchor_chirho(
            module_chirho,
            class_chirho
                .class_ty_vars_chirho()
                .iter()
                .zip(&head_chirho.types_chirho)
                .filter(|(var_chirho, _)| !decided_chirho.contains(var_chirho))
                .flat_map(|(_, type_chirho)| orph_names_of_type_chirho(*type_chirho)),
        )
    };
    match class_chirho.class_fun_deps_chirho() {
        [] => choose_chirho(&[]),
        fun_deps_chirho => {
            let anchors_chirho: Option<Vec<_>> = fun_deps_chirho
                .iter()
                .map(|(_, decided_chirho)| choose_chirho(decided_chirho))
                .collect();
            anchors_chirho?.first().copied()
        }
    }
}

/// `InstEnv`.
#[derive(Default, Debug)]
pub struct InstEnvChirho(RoughMapChirho<ClsInstChirho>);

impl InstEnvChirho {
    /// `extendInstEnv`.
    pub fn insert_chirho(&mut self, instance_chirho: ClsInstChirho) {
        self.0
            .insert_chirho(&instance_chirho.0.rough_chirho, instance_chirho);
    }

    /// `instEnvElts`.
    pub fn elems_chirho(&self) -> Vec<ClsInstChirho> {
        self.0.elems_chirho()
    }

    /// `memberInstEnv`, for an instance with the same head.
    pub fn find_identical_chirho(&self, instance_chirho: ClsInstChirho) -> Option<ClsInstChirho> {
        self.for_class_chirho(instance_chirho.class_name_chirho())
            .into_iter()
            .find(|other_chirho| other_chirho.identical_head_chirho(instance_chirho))
    }

    /// `instEnvEltsForClass`.
    fn for_class_chirho(&self, class_chirho: NameChirho) -> Vec<ClsInstChirho> {
        self.0.lookup_chirho(
            &[RoughMatchLookupTcChirho::KnownTcChirho(class_chirho)],
            RoughLookupChirho::UnifiersChirho,
        )
    }

    fn rough_chirho(&self, key_chirho: &[RoughMatchLookupTcChirho]) -> [Vec<ClsInstChirho>; 2] {
        [
            RoughLookupChirho::MatchesChirho,
            RoughLookupChirho::UnifiersChirho,
        ]
        .map(|wanted_chirho| self.0.lookup_chirho(key_chirho, wanted_chirho))
    }
}

/// `InstEnvs`: the instances of the program, and with them those of the libraries read so
/// far.
#[derive(Clone, Copy)]
pub struct InstEnvsChirho<'a> {
    pub local_chirho: &'a InstEnvChirho,
    /// `VisibleOrphanModules`: the modules below the one being checked.
    pub visible_chirho: &'a HashSet<ModuleChirho>,
}

/// `InstMatch`: an instance and what its variables are, nothing for one that the match
/// does not decide.
pub type InstMatchChirho = (ClsInstChirho, Vec<Option<TypeChirho>>);

/// `PotentialUnifiers`: the other instances that might match once more is known.
#[derive(Clone, Debug)]
pub enum PotentialUnifiersChirho {
    /// None that matter; whether the evidence is canonical, so that it may be used for any
    /// other constraint of the same type.
    NoUnifiersChirho {
        canonical_chirho: bool,
    },
    OneOrMoreUnifiersChirho(Vec<ClsInstChirho>),
}

impl PotentialUnifiersChirho {
    /// `nullUnifiers`.
    pub fn is_null_chirho(&self) -> bool {
        matches!(self, Self::NoUnifiersChirho { .. })
    }

    /// `someUnifiers`.
    fn some_chirho(&self) -> bool {
        !matches!(
            self,
            Self::NoUnifiersChirho {
                canonical_chirho: true
            }
        )
    }

    /// `getCoherentUnifiers`.
    pub fn coherent_chirho(&self) -> &[ClsInstChirho] {
        match self {
            Self::NoUnifiersChirho { .. } => &[],
            Self::OneOrMoreUnifiersChirho(instances_chirho) => instances_chirho,
        }
    }

    /// `<>`.
    fn append_chirho(self, other_chirho: Self) -> Self {
        match (self, other_chirho) {
            (
                Self::NoUnifiersChirho {
                    canonical_chirho: left_chirho,
                },
                Self::NoUnifiersChirho {
                    canonical_chirho: right_chirho,
                },
            ) => Self::NoUnifiersChirho {
                canonical_chirho: left_chirho && right_chirho,
            },
            (Self::NoUnifiersChirho { .. }, some_chirho) => some_chirho,
            (Self::OneOrMoreUnifiersChirho(mut instances_chirho), other_chirho) => {
                instances_chirho.extend(other_chirho.coherent_chirho());
                Self::OneOrMoreUnifiersChirho(instances_chirho)
            }
        }
    }

    /// `add_unifier`.
    fn add_chirho(self, instance_chirho: ClsInstChirho) -> Self {
        if !instance_chirho.is_incoherent_chirho() {
            let mut instances_chirho = vec![instance_chirho];
            instances_chirho.extend(self.coherent_chirho());
            return Self::OneOrMoreUnifiersChirho(instances_chirho);
        }
        match self {
            Self::NoUnifiersChirho { .. } if instance_chirho.is_non_canonical_chirho() => {
                Self::NoUnifiersChirho {
                    canonical_chirho: false,
                }
            }
            _ => self,
        }
    }
}

/// `ClsInstLookupResult`.
#[derive(Clone, Debug)]
pub struct ClsInstLookupResultChirho {
    /// The best instances that match: one, if all is well.
    pub matches_chirho: Vec<InstMatchChirho>,
    pub unifiers_chirho: PotentialUnifiersChirho,
    /// What Safe Haskell does not allow the one match to overlap.
    pub unsafe_overlapped_chirho: Vec<InstMatchChirho>,
}

/// `instanceBindFun`: a variable that stands for every type, as in checking that a default
/// method's type is general enough, is not to be replaced.
pub fn instance_bind_fun_chirho(var_chirho: TyVarChirho, _: TypeChirho) -> bool {
    !var_chirho.is_overlappable_ty_var_chirho()
}

/// `classInstances`: every visible instance of a class.
pub fn class_instances_chirho(
    envs_chirho: InstEnvsChirho<'_>,
    class_chirho: ClassChirho,
) -> Vec<ClsInstChirho> {
    let name_chirho = class_chirho.name_chirho();
    let mut instances_chirho = envs_chirho.local_chirho.for_class_chirho(name_chirho);
    instances_chirho.extend(with_library_instances_chirho(|library_chirho| {
        library_chirho.for_class_chirho(name_chirho)
    }));
    instances_chirho
        .retain(|instance_chirho| instance_chirho.is_visible_chirho(envs_chirho.visible_chirho));
    instances_chirho
}

/// `instEnvMatchesAndUnifiers`, for the candidates the rough match left.
fn matches_and_unifiers_chirho(
    [matches_chirho, unifiers_chirho]: [Vec<ClsInstChirho>; 2],
    visible_chirho: &HashSet<ModuleChirho>,
    types_chirho: &[TypeChirho],
) -> (Vec<InstMatchChirho>, PotentialUnifiersChirho) {
    let matches_chirho: Vec<InstMatchChirho> = matches_chirho
        .into_iter()
        .filter(|instance_chirho| instance_chirho.is_visible_chirho(visible_chirho))
        .filter_map(|instance_chirho| {
            let head_chirho = instance_chirho.head_chirho();
            let subst_chirho = tc_match_tys_chirho(&head_chirho.types_chirho, types_chirho)?;
            let arguments_chirho = head_chirho
                .vars_chirho
                .iter()
                .map(|var_chirho| subst_chirho.lookup_ty_var_chirho(*var_chirho))
                .collect();
            Some((instance_chirho, arguments_chirho))
        })
        .collect();
    let no_unifiers_chirho = PotentialUnifiersChirho::NoUnifiersChirho {
        canonical_chirho: true,
    };
    let unifiers_chirho = unifiers_chirho
        .into_iter()
        .filter(|instance_chirho| {
            instance_chirho.is_visible_chirho(visible_chirho)
                && !matches_chirho
                    .iter()
                    .any(|(match_chirho, _)| std::ptr::eq(match_chirho.0, instance_chirho.0))
        })
        .filter(|instance_chirho| {
            !matches!(
                tc_unify_tys_fg_chirho(
                    &always_bind_fam_chirho,
                    &instance_bind_fun_chirho,
                    &instance_chirho.head_chirho().types_chirho,
                    types_chirho,
                ),
                UnifyResultChirho::SurelyApartChirho
                    | UnifyResultChirho::MaybeApartChirho(
                        MaybeApartReasonChirho::InfiniteChirho,
                        _
                    )
            )
        })
        .collect::<Vec<_>>()
        .into_iter()
        .rfold(no_unifiers_chirho, PotentialUnifiersChirho::add_chirho);
    (matches_chirho, unifiers_chirho)
}

/// `lookupInstEnv`.
pub fn lookup_inst_env_chirho(
    check_overlap_safe_chirho: bool,
    envs_chirho: InstEnvsChirho<'_>,
    class_chirho: ClassChirho,
    types_chirho: &[TypeChirho],
) -> ClsInstLookupResultChirho {
    let mut key_chirho = rough_match_tcs_lookup_chirho(types_chirho);
    key_chirho.insert(
        0,
        RoughMatchLookupTcChirho::KnownTcChirho(class_chirho.name_chirho()),
    );
    let (mut matches_chirho, unifiers_chirho) = matches_and_unifiers_chirho(
        envs_chirho.local_chirho.rough_chirho(&key_chirho),
        envs_chirho.visible_chirho,
        types_chirho,
    );
    // Looking at an instance can read more interfaces, so the candidates are copied out.
    let (library_matches_chirho, library_unifiers_chirho) = matches_and_unifiers_chirho(
        with_library_instances_chirho(|library_chirho| library_chirho.rough_chirho(&key_chirho)),
        envs_chirho.visible_chirho,
        types_chirho,
    );
    matches_chirho.extend(library_matches_chirho);
    let unifiers_chirho = unifiers_chirho.append_chirho(library_unifiers_chirho);

    let best_chirho = prune_overlapped_matches_chirho(&matches_chirho);
    let unsafe_overlapped_chirho = match &best_chirho[..] {
        [(instance_chirho, _)]
            if check_overlap_safe_chirho && unsafe_top_instance_chirho(*instance_chirho) =>
        {
            let module_chirho = instance_chirho.name_chirho().module_chirho();
            let mut overlapped_chirho: Vec<_> = matches_chirho
                .into_iter()
                .filter(|(other_chirho, _)| {
                    other_chirho.name_chirho().module_chirho() != module_chirho
                        && !other_chirho.is_overlappable_chirho()
                })
                .collect();
            overlapped_chirho.reverse();
            overlapped_chirho
        }
        _ => Vec::new(),
    };
    let unifiers_chirho = match best_chirho.first() {
        Some((instance_chirho, _)) if instance_chirho.is_incoherent_chirho() => {
            PotentialUnifiersChirho::NoUnifiersChirho {
                canonical_chirho: !(instance_chirho.is_non_canonical_chirho()
                    && unifiers_chirho.some_chirho()),
            }
        }
        _ => unifiers_chirho,
    };
    ClsInstLookupResultChirho {
        matches_chirho: best_chirho,
        unifiers_chirho,
        unsafe_overlapped_chirho,
    }
}

/// `unsafeTopInstance`.
fn unsafe_top_instance_chirho(instance_chirho: ClsInstChirho) -> bool {
    instance_chirho.flag_chirho().is_safe_overlap_chirho
        && (instance_chirho.is_orphan_chirho()
            || instance_chirho
                .head_chirho()
                .class_chirho
                .class_arity_chirho()
                > 1)
}

/// `LookupInstanceErrReason`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LookupInstanceErrReasonChirho {
    NotExactChirho,
    /// The arguments leave some of the instance's variables open.
    FlexiVarChirho,
    NotFoundChirho,
}

/// `lookupUniqueInstEnv`: the one instance for these types as they are.
pub fn lookup_unique_inst_env_chirho(
    envs_chirho: InstEnvsChirho<'_>,
    class_chirho: ClassChirho,
    types_chirho: &[TypeChirho],
) -> Result<(ClsInstChirho, Vec<TypeChirho>), LookupInstanceErrReasonChirho> {
    let result_chirho = lookup_inst_env_chirho(false, envs_chirho, class_chirho, types_chirho);
    match &result_chirho.matches_chirho[..] {
        [(instance_chirho, arguments_chirho)] => arguments_chirho
            .iter()
            .copied()
            .collect::<Option<Vec<_>>>()
            .map(|arguments_chirho| (*instance_chirho, arguments_chirho))
            .ok_or(LookupInstanceErrReasonChirho::FlexiVarChirho),
        _ => Err(LookupInstanceErrReasonChirho::NotFoundChirho),
    }
}

/// `InstMatches`: the matches that are left, and those that are out but still rule out
/// others (GHC's Note [Instance overlap and guards]).
#[derive(Default)]
struct InstMatchesChirho {
    matches_chirho: Vec<InstMatchChirho>,
    guards_chirho: Vec<ClsInstChirho>,
}

/// `pruneOverlappedMatches`.
fn prune_overlapped_matches_chirho(all_chirho: &[InstMatchChirho]) -> Vec<InstMatchChirho> {
    all_chirho
        .iter()
        .rfold(InstMatchesChirho::default(), |old_chirho, new_chirho| {
            insert_overlapping_chirho(new_chirho, old_chirho)
        })
        .matches_chirho
}

/// `insert_overlapping`.
fn insert_overlapping_chirho(
    new_chirho: &InstMatchChirho,
    old_chirho: InstMatchesChirho,
) -> InstMatchesChirho {
    let new_instance_chirho = new_chirho.0;
    if old_chirho
        .guards_chirho
        .iter()
        .any(|guard_chirho| guard_chirho.overrides_chirho(new_instance_chirho))
    {
        return old_chirho;
    }
    let mut guards_chirho = old_chirho.guards_chirho;
    let mut kept_chirho = Vec::new();
    let mut rest_chirho = old_chirho.matches_chirho.into_iter();
    while let Some(item_chirho) = rest_chirho.next() {
        let old_instance_chirho = item_chirho.0;
        if new_instance_chirho.overrides_chirho(old_instance_chirho) {
            if !new_instance_chirho.is_overlapping_chirho()
                && old_instance_chirho.is_overlapping_chirho()
            {
                guards_chirho.push(old_instance_chirho);
            }
        } else if old_instance_chirho.overrides_chirho(new_instance_chirho) {
            let mut others_chirho = vec![item_chirho];
            others_chirho.extend(rest_chirho);
            if !old_instance_chirho.is_overlapping_chirho()
                && new_instance_chirho.is_overlapping_chirho()
            {
                others_chirho.retain(|(other_chirho, _)| {
                    !new_instance_chirho.overrides_chirho(*other_chirho)
                });
                guards_chirho.push(new_instance_chirho);
            }
            kept_chirho.extend(others_chirho);
            return InstMatchesChirho {
                matches_chirho: kept_chirho,
                guards_chirho,
            };
        } else if old_instance_chirho.is_incoherent_chirho() {
            // Any other match is as good.
        } else if new_instance_chirho.is_incoherent_chirho() {
            kept_chirho.push(item_chirho);
            kept_chirho.extend(rest_chirho);
            return InstMatchesChirho {
                matches_chirho: kept_chirho,
                guards_chirho,
            };
        } else {
            kept_chirho.push(item_chirho);
        }
    }
    kept_chirho.push(new_chirho.clone());
    InstMatchesChirho {
        matches_chirho: kept_chirho,
        guards_chirho,
    }
}
