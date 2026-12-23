-- For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

{-# OPTIONS_GHC -Wno-orphans #-}

-- | GHC.Iface.Type as a stream. Constructors are numbered in the order the reader's
-- `types_chirho.rs` declares them.
-- workflow: next-pipeline-chirho/sources-chirho/library-interfaces-chirho
module EncodeTypeChirho () where

import GHC.Core.Coercion.Axiom (Role(..))
import GHC.Core.TyCo.Rep (CoSel(..), FunSel(..), UnivCoProvenance(..))
import GHC.Core.TyCon (TyConBndrVis(..))
import GHC.Data.FastString (fsLit)
import GHC.Iface.Type
import GHC.Types.Basic (LeftOrRight(..), PromotionFlag(..), TupleSort(..))
import GHC.Types.Var (Specificity(..), VarBndr(..))

import StreamChirho

instance EncodeChirho IfLclName where
  encodeChirho = encodeChirho . ifLclNameFS

instance EncodeChirho Role where
  encodeChirho roleChirho = case roleChirho of
    Nominal -> tagChirho 0 []
    Representational -> tagChirho 1 []
    Phantom -> tagChirho 2 []

instance EncodeChirho Specificity where
  encodeChirho specificityChirho = case specificityChirho of
    InferredSpec -> tagChirho 0 []
    SpecifiedSpec -> tagChirho 1 []

instance EncodeChirho ForAllTyFlag where
  encodeChirho flagChirho = case flagChirho of
    Invisible InferredSpec -> tagChirho 0 []
    Invisible SpecifiedSpec -> tagChirho 1 []
    Required -> tagChirho 2 []

instance EncodeChirho FunTyFlag where
  encodeChirho flagChirho = case flagChirho of
    FTF_T_T -> tagChirho 0 []
    FTF_T_C -> tagChirho 1 []
    FTF_C_T -> tagChirho 2 []
    FTF_C_C -> tagChirho 3 []

instance EncodeChirho TyConBndrVis where
  encodeChirho visibilityChirho = case visibilityChirho of
    NamedTCB flagChirho -> tagChirho 0 [encodeChirho flagChirho]
    AnonTCB -> tagChirho 1 []

instance EncodeChirho PromotionFlag where
  encodeChirho flagChirho = case flagChirho of
    NotPromoted -> tagChirho 0 []
    IsPromoted -> tagChirho 1 []

instance EncodeChirho TupleSort where
  encodeChirho sortChirho = case sortChirho of
    BoxedTuple -> tagChirho 0 []
    UnboxedTuple -> tagChirho 1 []
    ConstraintTuple -> tagChirho 2 []

instance EncodeChirho LeftOrRight where
  encodeChirho sideChirho = case sideChirho of
    CLeft -> tagChirho 0 []
    CRight -> tagChirho 1 []

instance (EncodeChirho aChirho, EncodeChirho bChirho) => EncodeChirho (VarBndr aChirho bChirho) where
  encodeChirho (Bndr variableChirho flagChirho) = encodeChirho variableChirho <> encodeChirho flagChirho

instance EncodeChirho IfaceBndr where
  encodeChirho binderChirho = case binderChirho of
    IfaceIdBndr idChirho -> tagChirho 0 [encodeChirho idChirho]
    IfaceTvBndr variableChirho -> tagChirho 1 [encodeChirho variableChirho]

instance EncodeChirho IfaceTyLit where
  encodeChirho literalChirho = case literalChirho of
    -- Naturals of any size, as decimal digits.
    IfaceNumTyLit valueChirho -> tagChirho 0 [encodeChirho (fsLit (show valueChirho))]
    IfaceStrTyLit textChirho -> tagChirho 1 [encodeChirho textChirho]
    IfaceCharTyLit characterChirho -> tagChirho 2 [numberChirho (fromEnum characterChirho)]

instance EncodeChirho IfaceTyConSort where
  encodeChirho sortChirho = case sortChirho of
    IfaceNormalTyCon -> tagChirho 0 []
    IfaceTupleTyCon arityChirho tupleChirho ->
      tagChirho 1 [numberChirho arityChirho, encodeChirho tupleChirho]
    IfaceSumTyCon arityChirho -> tagChirho 2 [numberChirho arityChirho]
    IfaceEqualityTyCon -> tagChirho 3 []

instance EncodeChirho IfaceTyConInfo where
  encodeChirho (IfaceTyConInfo promotedChirho sortChirho) =
    encodeChirho promotedChirho <> encodeChirho sortChirho

instance EncodeChirho IfaceTyCon where
  encodeChirho (IfaceTyCon nameChirho infoChirho) = encodeChirho nameChirho <> encodeChirho infoChirho

instance EncodeChirho IfaceAppArgs where
  encodeChirho = encodeChirho . listChirho
    where
      listChirho IA_Nil = []
      listChirho (IA_Arg typeChirho flagChirho restChirho) =
        (typeChirho, flagChirho) : listChirho restChirho

instance EncodeChirho IfaceType where
  encodeChirho typeChirho = case typeChirho of
    IfaceFreeTyVar _ -> error "a free type variable in an interface"
    IfaceTyVar nameChirho -> tagChirho 0 [encodeChirho nameChirho]
    IfaceLitTy literalChirho -> tagChirho 1 [encodeChirho literalChirho]
    IfaceAppTy functionChirho argumentsChirho ->
      tagChirho 2 [encodeChirho functionChirho, encodeChirho argumentsChirho]
    IfaceFunTy flagChirho multChirho domainChirho rangeChirho ->
      tagChirho 3 [ encodeChirho flagChirho, encodeChirho multChirho
                  , encodeChirho domainChirho, encodeChirho rangeChirho ]
    IfaceForAllTy binderChirho bodyChirho ->
      tagChirho 4 [encodeChirho binderChirho, encodeChirho bodyChirho]
    IfaceTyConApp conChirho argumentsChirho ->
      tagChirho 5 [encodeChirho conChirho, encodeChirho argumentsChirho]
    IfaceCastTy bodyChirho coercionChirho ->
      tagChirho 6 [encodeChirho bodyChirho, encodeChirho coercionChirho]
    IfaceCoercionTy coercionChirho -> tagChirho 7 [encodeChirho coercionChirho]
    IfaceTupleTy sortChirho promotedChirho argumentsChirho ->
      tagChirho 8 [encodeChirho sortChirho, encodeChirho promotedChirho, encodeChirho argumentsChirho]

instance EncodeChirho IfaceMCoercion where
  encodeChirho coercionChirho = case coercionChirho of
    IfaceMRefl -> tagChirho 0 []
    IfaceMCo innerChirho -> tagChirho 1 [encodeChirho innerChirho]

instance EncodeChirho IfaceAxiomRule where
  encodeChirho ruleChirho = case ruleChirho of
    IfaceAR_X nameChirho -> tagChirho 0 [encodeChirho nameChirho]
    IfaceAR_B nameChirho branchChirho -> tagChirho 1 [encodeChirho nameChirho, numberChirho branchChirho]
    IfaceAR_U nameChirho -> tagChirho 2 [encodeChirho nameChirho]

instance EncodeChirho UnivCoProvenance where
  encodeChirho provenanceChirho = case provenanceChirho of
    PhantomProv -> tagChirho 0 []
    ProofIrrelProv -> tagChirho 1 []
    PluginProv textChirho -> tagChirho 2 [encodeChirho (fsLit textChirho)]

instance EncodeChirho FunSel where
  encodeChirho selectorChirho = case selectorChirho of
    SelMult -> tagChirho 0 []
    SelArg -> tagChirho 1 []
    SelRes -> tagChirho 2 []

instance EncodeChirho CoSel where
  encodeChirho selectorChirho = case selectorChirho of
    SelTyCon indexChirho roleChirho -> tagChirho 0 [numberChirho indexChirho, encodeChirho roleChirho]
    SelFun functionChirho -> tagChirho 1 [encodeChirho functionChirho]
    SelForAll -> tagChirho 2 []

instance EncodeChirho IfaceCoercion where
  encodeChirho coercionChirho = case coercionChirho of
    IfaceReflCo typeChirho -> tagChirho 0 [encodeChirho typeChirho]
    IfaceGReflCo roleChirho typeChirho innerChirho ->
      tagChirho 1 [encodeChirho roleChirho, encodeChirho typeChirho, encodeChirho innerChirho]
    IfaceFunCo roleChirho multChirho domainChirho rangeChirho ->
      tagChirho 2 [ encodeChirho roleChirho, encodeChirho multChirho
                  , encodeChirho domainChirho, encodeChirho rangeChirho ]
    IfaceTyConAppCo roleChirho conChirho argumentsChirho ->
      tagChirho 3 [encodeChirho roleChirho, encodeChirho conChirho, encodeChirho argumentsChirho]
    IfaceAppCo functionChirho argumentChirho ->
      tagChirho 4 [encodeChirho functionChirho, encodeChirho argumentChirho]
    IfaceForAllCo binderChirho leftChirho rightChirho kindChirho bodyChirho ->
      tagChirho 5 [ encodeChirho binderChirho, encodeChirho leftChirho, encodeChirho rightChirho
                  , encodeChirho kindChirho, encodeChirho bodyChirho ]
    IfaceCoVarCo nameChirho -> tagChirho 6 [encodeChirho nameChirho]
    IfaceAxiomCo ruleChirho argumentsChirho ->
      tagChirho 7 [encodeChirho ruleChirho, encodeChirho argumentsChirho]
    IfaceUnivCo provenanceChirho roleChirho leftChirho rightChirho dependenciesChirho ->
      tagChirho 8 [ encodeChirho provenanceChirho, encodeChirho roleChirho, encodeChirho leftChirho
                  , encodeChirho rightChirho, encodeChirho dependenciesChirho ]
    IfaceSymCo innerChirho -> tagChirho 9 [encodeChirho innerChirho]
    IfaceTransCo firstChirho secondChirho ->
      tagChirho 10 [encodeChirho firstChirho, encodeChirho secondChirho]
    IfaceSelCo selectorChirho innerChirho ->
      tagChirho 11 [encodeChirho selectorChirho, encodeChirho innerChirho]
    IfaceLRCo sideChirho innerChirho -> tagChirho 12 [encodeChirho sideChirho, encodeChirho innerChirho]
    IfaceInstCo innerChirho argumentChirho ->
      tagChirho 13 [encodeChirho innerChirho, encodeChirho argumentChirho]
    IfaceKindCo innerChirho -> tagChirho 14 [encodeChirho innerChirho]
    IfaceSubCo innerChirho -> tagChirho 15 [encodeChirho innerChirho]
    IfaceFreeCoVar _ -> error "a free coercion variable in an interface"
    IfaceHoleCo _ -> error "a coercion hole in an interface"
