// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! `GHC.Iface.Syntax`: declarations, instances, exports and warnings as an interface
//! holds them, under GHC's own names and in GHC's order of fields. Nothing here is
//! checked. An `IfaceId` has no `ifIdInfo`: that describes GHC's compiled code.
//! workflow: next-pipeline-chirho/sources-chirho/library-interfaces-chirho

use super::codec_chirho::{interface_enum_chirho, interface_struct_chirho};
use super::tables_chirho::{InterfaceOccNameChirho, NameIdChirho, StringIdChirho};
use super::types_chirho::*;

interface_enum_chirho! {
    /// What a module exports.
    pub enum AvailInfoChirho {
        /// A variable, or a pattern synonym's field.
        0 => AvailChirho(name_chirho: NameIdChirho),
        /// A type or class and the pieces of it that are exported. It is itself exported
        /// only if it is the first of them.
        1 => AvailTcChirho(parent_chirho: NameIdChirho, pieces_chirho: Vec<NameIdChirho>),
    }
}

interface_enum_chirho! {
    #[derive(Copy)]
    pub enum FixityDirectionChirho {
        0 => InfixLChirho,
        1 => InfixRChirho,
        2 => InfixNChirho,
    }
}

interface_struct_chirho! {
    #[derive(Copy)]
    pub struct FixityChirho {
        /// One more than the level: the function arrow's level is -1.
        pub level_plus_one_chirho: u32,
        pub direction_chirho: FixityDirectionChirho,
    }
}

impl FixityChirho {
    pub fn level_chirho(self) -> i32 {
        // Levels run from -1 to 9.
        self.level_plus_one_chirho.cast_signed() - 1
    }
}

interface_enum_chirho! {
    /// How the program spelled something GHC may print again.
    #[derive(Copy)]
    pub enum SourceTextChirho {
        0 => NoSourceTextChirho,
        1 => SourceTextChirho(text_chirho: StringIdChirho),
    }
}

interface_struct_chirho! {
    /// The C header of a `CTYPE` pragma.
    #[derive(Copy)]
    pub struct HeaderChirho {
        pub source_chirho: SourceTextChirho,
        pub header_chirho: StringIdChirho,
    }
}

interface_struct_chirho! {
    /// A `CTYPE` pragma: the C type a data type stands for in `capi` calls.
    #[derive(Copy)]
    pub struct CTypeChirho {
        pub source_chirho: SourceTextChirho,
        pub header_chirho: Option<HeaderChirho>,
        pub type_source_chirho: SourceTextChirho,
        pub type_chirho: StringIdChirho,
    }
}

interface_enum_chirho! {
    pub enum InjectivityChirho {
        0 => NotInjectiveChirho,
        /// One flag for each parameter of the family, kind parameters included.
        1 => InjectiveChirho(flags_chirho: Vec<bool>),
    }
}

interface_struct_chirho! {
    #[derive(Copy)]
    pub struct FieldLabelChirho {
        /// `DuplicateRecordFields` was on where the field is declared.
        pub fl_has_duplicate_record_fields_chirho: bool,
        /// `FieldSelectors` was on there.
        pub fl_has_field_selector_chirho: bool,
        /// The selector function; its spelling is the field's.
        pub fl_selector_chirho: NameIdChirho,
    }
}

interface_enum_chirho! {
    #[derive(Copy)]
    pub enum CbvMarkChirho {
        0 => MarkedCbvChirho,
        1 => NotMarkedCbvChirho,
    }
}

interface_enum_chirho! {
    /// GHC's `Either IfaceTyCon IfaceDecl` in [`IfaceIdDetailsChirho::IfRecSelIdChirho`].
    pub enum RecSelParentChirho {
        0 => RecSelDataChirho(con_chirho: IfaceTyConChirho),
        /// The pattern synonym's whole declaration.
        1 => RecSelPatSynChirho(pattern_chirho: Box<IfaceDeclChirho>),
    }
}

interface_enum_chirho! {
    pub enum IfaceIdDetailsChirho {
        0 => IfVanillaIdChirho,
        1 => IfWorkerLikeIdChirho(marks_chirho: Vec<CbvMarkChirho>),
        2 => IfRecSelIdChirho {
            parent_chirho: RecSelParentChirho,
            /// The parent's first constructor, or the pattern synonym.
            first_con_chirho: NameIdChirho,
            /// The field's type mentions an existential, so it cannot be a function.
            naughty_chirho: bool,
            label_chirho: FieldLabelChirho,
        },
        3 => IfDFunIdChirho,
    }
}

interface_enum_chirho! {
    /// How GHC stores a constructor's field.
    pub enum IfaceBangChirho {
        0 => IfNoBangChirho,
        1 => IfStrictChirho,
        2 => IfUnpackChirho,
        3 => IfUnpackCoChirho(coercion_chirho: IfaceCoercionChirho),
    }
}

interface_enum_chirho! {
    #[derive(Copy)]
    pub enum SrcUnpackednessChirho {
        /// `{-# UNPACK #-}`
        0 => SrcUnpackChirho,
        /// `{-# NOUNPACK #-}`
        1 => SrcNoUnpackChirho,
        2 => NoSrcUnpackChirho,
    }
}

interface_enum_chirho! {
    #[derive(Copy)]
    pub enum SrcStrictnessChirho {
        /// `~`
        0 => SrcLazyChirho,
        /// `!`
        1 => SrcStrictChirho,
        2 => NoSrcStrictChirho,
    }
}

interface_struct_chirho! {
    /// What the program wrote on a constructor's field.
    #[derive(Copy)]
    pub struct IfaceSrcBangChirho {
        pub unpackedness_chirho: SrcUnpackednessChirho,
        pub strictness_chirho: SrcStrictnessChirho,
    }
}

interface_struct_chirho! {
    pub struct IfaceConDeclChirho {
        pub if_con_name_chirho: NameIdChirho,
        /// GHC has a wrapper for it.
        pub if_con_wrapper_chirho: bool,
        /// It was declared infix.
        pub if_con_infix_chirho: bool,
        pub if_con_ex_tcvs_chirho: Vec<IfaceBndrChirho>,
        /// All its type variables, in the order the program gives them. The universal ones
        /// are spelled as the type constructor's parameters.
        pub if_con_user_tv_binders_chirho: Vec<IfaceForAllBndrChirho>,
        /// What a GADT constructor says a universal variable is equal to.
        pub if_con_eq_spec_chirho: Vec<(IfLclNameChirho, IfaceTypeChirho)>,
        pub if_con_ctxt_chirho: IfaceContextChirho,
        pub if_con_arg_tys_chirho: Vec<(IfaceMultChirho, IfaceTypeChirho)>,
        pub if_con_fields_chirho: Vec<FieldLabelChirho>,
        /// Empty, or one for each argument.
        pub if_con_stricts_chirho: Vec<IfaceBangChirho>,
        /// Empty, or one for each argument.
        pub if_con_src_stricts_chirho: Vec<IfaceSrcBangChirho>,
    }
}

interface_enum_chirho! {
    pub enum IfaceConDeclsChirho {
        0 => IfAbstractTyConChirho,
        /// The flag is for `type data`.
        1 => IfDataTyConChirho(type_data_chirho: bool, constructors_chirho: Vec<IfaceConDeclChirho>),
        2 => IfNewTyConChirho(constructor_chirho: Box<IfaceConDeclChirho>),
    }
}

impl IfaceConDeclsChirho {
    /// GHC's `visibleIfConDecls`.
    pub fn visible_chirho(&self) -> &[IfaceConDeclChirho] {
        match self {
            Self::IfAbstractTyConChirho => &[],
            Self::IfDataTyConChirho(_, constructors_chirho) => constructors_chirho,
            Self::IfNewTyConChirho(constructor_chirho) => std::slice::from_ref(constructor_chirho),
        }
    }
}

interface_enum_chirho! {
    pub enum IfaceTyConParentChirho {
        0 => IfNoParentChirho,
        /// A data family's instance: its axiom, the family, the instance's arguments.
        1 => IfDataInstanceChirho(
            axiom_chirho: NameIdChirho,
            family_chirho: IfaceTyConChirho,
            arguments_chirho: IfaceAppArgsChirho,
        ),
    }
}

interface_struct_chirho! {
    pub struct IfaceAxBranchChirho {
        pub ifaxb_ty_vars_chirho: Vec<IfaceTvBndrChirho>,
        pub ifaxb_eta_ty_vars_chirho: Vec<IfaceTvBndrChirho>,
        pub ifaxb_co_vars_chirho: Vec<IfaceIdBndrChirho>,
        pub ifaxb_lhs_chirho: IfaceAppArgsChirho,
        pub ifaxb_roles_chirho: Vec<RoleChirho>,
        pub ifaxb_rhs_chirho: IfaceTypeChirho,
        /// The earlier branches it is not compatible with.
        pub ifaxb_incomps_chirho: Vec<u32>,
    }
}

interface_enum_chirho! {
    pub enum IfaceFamTyConFlavChirho {
        0 => IfaceDataFamilyTyConChirho,
        1 => IfaceOpenSynFamilyTyConChirho,
        /// The axiom's name and its branches; nothing for a family without equations.
        2 => IfaceClosedSynFamilyTyConChirho(branches_chirho: Option<(NameIdChirho, Vec<IfaceAxBranchChirho>)>),
        3 => IfaceAbstractClosedSynFamilyTyConChirho,
        4 => IfaceBuiltInSynFamTyConChirho,
    }
}

interface_enum_chirho! {
    /// `DefMethSpec IfaceType`. The method's name is its class operation's with `$dm`
    /// before it.
    pub enum DefMethSpecChirho {
        0 => VanillaDmChirho,
        /// The type a default signature gives.
        1 => GenericDmChirho(type_chirho: IfaceTypeChirho),
    }
}

interface_struct_chirho! {
    pub struct IfaceClassOpChirho {
        pub name_chirho: NameIdChirho,
        /// Without the class's own variables and constraint.
        pub type_chirho: IfaceTypeChirho,
        pub default_chirho: Option<DefMethSpecChirho>,
    }
}

interface_struct_chirho! {
    /// An associated family and the default its class gives.
    pub struct IfaceAtChirho {
        pub family_chirho: IfaceDeclChirho,
        pub default_chirho: Option<IfaceTypeChirho>,
    }
}

interface_enum_chirho! {
    /// A `MINIMAL` pragma, by the methods' spellings.
    pub enum IfaceBooleanFormulaChirho {
        0 => IfVarChirho(method_chirho: IfLclNameChirho),
        1 => IfAndChirho(parts_chirho: Vec<IfaceBooleanFormulaChirho>),
        2 => IfOrChirho(parts_chirho: Vec<IfaceBooleanFormulaChirho>),
        3 => IfParensChirho(inner_chirho: Box<IfaceBooleanFormulaChirho>),
    }
}

interface_enum_chirho! {
    pub enum IfaceClassBodyChirho {
        0 => IfAbstractClassChirho,
        1 => IfConcreteClassChirho {
            if_class_ctxt_chirho: IfaceContextChirho,
            if_ats_chirho: Vec<IfaceAtChirho>,
            if_sigs_chirho: Vec<IfaceClassOpChirho>,
            if_min_def_chirho: IfaceBooleanFormulaChirho,
            /// Its dictionary is its only method or superclass.
            if_unary_chirho: bool,
        },
    }
}

/// A functional dependency: the parameters on each side of the arrow.
pub type FunDepChirho = (Vec<IfLclNameChirho>, Vec<IfLclNameChirho>);

interface_enum_chirho! {
    pub enum IfaceDeclChirho {
        0 => IfaceIdChirho {
            if_name_chirho: NameIdChirho,
            if_type_chirho: IfaceTypeChirho,
            if_id_details_chirho: IfaceIdDetailsChirho,
        },
        1 => IfaceDataChirho {
            if_name_chirho: NameIdChirho,
            if_binders_chirho: Vec<IfaceTyConBinderChirho>,
            if_res_kind_chirho: IfaceKindChirho,
            if_c_type_chirho: Option<CTypeChirho>,
            if_roles_chirho: Vec<RoleChirho>,
            /// The context before the type, which `DatatypeContexts` allows.
            if_ctxt_chirho: IfaceContextChirho,
            if_cons_chirho: IfaceConDeclsChirho,
            if_gadt_syntax_chirho: bool,
            if_parent_chirho: IfaceTyConParentChirho,
        },
        2 => IfaceSynonymChirho {
            if_name_chirho: NameIdChirho,
            if_roles_chirho: Vec<RoleChirho>,
            if_binders_chirho: Vec<IfaceTyConBinderChirho>,
            if_res_kind_chirho: IfaceKindChirho,
            if_syn_rhs_chirho: IfaceTypeChirho,
        },
        3 => IfaceFamilyChirho {
            if_name_chirho: NameIdChirho,
            if_res_var_chirho: Option<IfLclNameChirho>,
            if_binders_chirho: Vec<IfaceTyConBinderChirho>,
            if_res_kind_chirho: IfaceKindChirho,
            if_fam_flav_chirho: IfaceFamTyConFlavChirho,
            if_fam_inj_chirho: InjectivityChirho,
        },
        4 => IfaceClassChirho {
            if_name_chirho: NameIdChirho,
            if_roles_chirho: Vec<RoleChirho>,
            if_binders_chirho: Vec<IfaceTyConBinderChirho>,
            if_fds_chirho: Vec<FunDepChirho>,
            if_body_chirho: IfaceClassBodyChirho,
        },
        5 => IfaceAxiomChirho {
            if_name_chirho: NameIdChirho,
            if_ty_con_chirho: IfaceTyConChirho,
            if_role_chirho: RoleChirho,
            if_ax_branches_chirho: Vec<IfaceAxBranchChirho>,
        },
        6 => IfacePatSynChirho {
            if_name_chirho: NameIdChirho,
            if_pat_is_infix_chirho: bool,
            /// The matcher, and whether it takes a dummy argument.
            if_pat_matcher_chirho: (NameIdChirho, bool),
            /// The builder of one that can be an expression, likewise.
            if_pat_builder_chirho: Option<(NameIdChirho, bool)>,
            if_pat_univ_bndrs_chirho: Vec<IfaceForAllSpecBndrChirho>,
            if_pat_ex_bndrs_chirho: Vec<IfaceForAllSpecBndrChirho>,
            if_pat_prov_ctxt_chirho: IfaceContextChirho,
            if_pat_req_ctxt_chirho: IfaceContextChirho,
            if_pat_args_chirho: Vec<IfaceTypeChirho>,
            if_pat_ty_chirho: IfaceTypeChirho,
            if_field_labels_chirho: Vec<FieldLabelChirho>,
        },
    }
}

interface_enum_chirho! {
    #[derive(Copy)]
    pub enum IsOrphanChirho {
        0 => IsOrphanChirho,
        /// A name of the instance's own module that its head mentions.
        1 => NotOrphanChirho(witness_chirho: InterfaceOccNameChirho),
    }
}

interface_enum_chirho! {
    #[derive(Copy)]
    pub enum OverlapModeChirho {
        0 => NoOverlapChirho(source_chirho: SourceTextChirho),
        1 => OverlappableChirho(source_chirho: SourceTextChirho),
        2 => OverlappingChirho(source_chirho: SourceTextChirho),
        3 => OverlapsChirho(source_chirho: SourceTextChirho),
        4 => IncoherentChirho(source_chirho: SourceTextChirho),
        /// `INCOHERENT` where the choice may be specialised.
        5 => NonCanonicalChirho(source_chirho: SourceTextChirho),
    }
}

interface_struct_chirho! {
    #[derive(Copy)]
    pub struct OverlapFlagChirho {
        pub overlap_mode_chirho: OverlapModeChirho,
        pub is_safe_overlap_chirho: bool,
    }
}

interface_struct_chirho! {
    /// An instance. Its head and context are the type of its dictionary function.
    pub struct IfaceClsInstChirho {
        pub if_inst_cls_chirho: NameIdChirho,
        /// The type constructor at the head of each argument, nothing for a variable.
        pub if_inst_tys_chirho: Vec<Option<IfaceTyConChirho>>,
        pub if_dfun_chirho: NameIdChirho,
        pub if_oflag_chirho: OverlapFlagChirho,
        pub if_inst_orph_chirho: IsOrphanChirho,
        pub if_inst_warn_chirho: Option<IfaceWarningTxtChirho>,
    }
}

interface_struct_chirho! {
    /// A family's instance. Its equation is its axiom's one branch.
    pub struct IfaceFamInstChirho {
        pub if_fam_inst_fam_chirho: NameIdChirho,
        pub if_fam_inst_tys_chirho: Vec<Option<IfaceTyConChirho>>,
        pub if_fam_inst_axiom_chirho: NameIdChirho,
        pub if_fam_inst_orph_chirho: IsOrphanChirho,
    }
}

interface_struct_chirho! {
    #[derive(Copy)]
    pub struct IfaceStringLiteralChirho {
        pub source_chirho: SourceTextChirho,
        pub text_chirho: StringIdChirho,
    }
}

/// A line of a warning and the names it mentions.
pub type WarningLineChirho = (IfaceStringLiteralChirho, Vec<NameIdChirho>);

interface_enum_chirho! {
    pub enum IfaceWarningTxtChirho {
        0 => IfWarningTxtChirho {
            category_chirho: Option<StringIdChirho>,
            source_chirho: SourceTextChirho,
            lines_chirho: Vec<WarningLineChirho>,
        },
        1 => IfDeprecatedTxtChirho(source_chirho: SourceTextChirho, lines_chirho: Vec<WarningLineChirho>),
    }
}

interface_enum_chirho! {
    pub enum IfaceWarningsChirho {
        /// On the module.
        0 => IfWarnAllChirho(warning_chirho: IfaceWarningTxtChirho),
        /// On declarations of the module, and on names as this module exports them.
        1 => IfWarnSomeChirho(
            declarations_chirho: Vec<(InterfaceOccNameChirho, IfaceWarningTxtChirho)>,
            exports_chirho: Vec<(NameIdChirho, IfaceWarningTxtChirho)>,
        ),
    }
}

interface_struct_chirho! {
    /// An exported `default` declaration.
    pub struct IfaceDefaultChirho {
        pub if_default_cls_chirho: NameIdChirho,
        pub if_default_tys_chirho: Vec<IfaceTypeChirho>,
        pub if_default_warn_chirho: Option<IfaceWarningTxtChirho>,
    }
}

interface_struct_chirho! {
    /// A `COMPLETE` pragma.
    pub struct IfaceCompleteMatchChirho {
        pub constructors_chirho: Vec<NameIdChirho>,
        /// The type it is for, if the pragma names one.
        pub type_chirho: Option<NameIdChirho>,
    }
}

interface_enum_chirho! {
    #[derive(Copy)]
    pub enum SafeHaskellModeChirho {
        0 => SfNoneChirho,
        1 => SfUnsafeChirho,
        2 => SfTrustworthyChirho,
        3 => SfSafeChirho,
        4 => SfSafeInferredChirho,
        5 => SfIgnoreChirho,
    }
}
