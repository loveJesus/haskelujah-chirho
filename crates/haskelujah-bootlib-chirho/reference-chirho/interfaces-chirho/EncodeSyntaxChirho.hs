-- For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

{-# LANGUAGE FlexibleInstances #-}
{-# OPTIONS_GHC -Wno-orphans #-}

-- | GHC.Iface.Syntax as a stream: declarations, instances, exports and warnings.
-- Constructors and fields stand in the order the reader's `syntax_chirho.rs` declares
-- them. An `IfaceId`'s `ifIdInfo` (arity, strictness, inlining, unfolding) is left out:
-- it describes GHC's own compiled code.
-- workflow: next-pipeline-chirho/sources-chirho/library-interfaces-chirho
module EncodeSyntaxChirho () where

import GHC.Core (IsOrphan(..))
import GHC.Core.TyCon (Injectivity(..))
import GHC.Iface.Syntax
import GHC.Types.Avail (AvailInfo(..))
import GHC.Types.Basic
  (CbvMark(..), DefMethSpec(..), OverlapFlag(..), OverlapMode(..))
import GHC.Types.FieldLabel
import GHC.Types.Fixity (Fixity(..), FixityDirection(..))
import GHC.Types.ForeignCall (CType(..), Header(..))
import GHC.Types.SourceText (SourceText(..))
import GHC.Unit.Module.Warnings (WarningCategory(..))

import EncodeTypeChirho ()
import StreamChirho

instance EncodeChirho AvailInfo where
  encodeChirho availChirho = case availChirho of
    Avail nameChirho -> tagChirho 0 [encodeChirho nameChirho]
    AvailTC parentChirho piecesChirho ->
      tagChirho 1 [encodeChirho parentChirho, encodeChirho piecesChirho]

instance EncodeChirho FixityDirection where
  encodeChirho directionChirho = case directionChirho of
    InfixL -> tagChirho 0 []
    InfixR -> tagChirho 1 []
    InfixN -> tagChirho 2 []

-- | The function arrow's level is -1, so a level is written one higher.
instance EncodeChirho Fixity where
  encodeChirho (Fixity levelChirho directionChirho) =
    numberChirho (levelChirho + 1) <> encodeChirho directionChirho

instance EncodeChirho SourceText where
  encodeChirho sourceChirho = case sourceChirho of
    NoSourceText -> tagChirho 0 []
    SourceText textChirho -> tagChirho 1 [encodeChirho textChirho]

instance EncodeChirho Header where
  encodeChirho (Header sourceChirho textChirho) = encodeChirho sourceChirho <> encodeChirho textChirho

instance EncodeChirho CType where
  encodeChirho (CType sourceChirho headerChirho typeChirho) =
    encodeChirho sourceChirho <> encodeChirho headerChirho <> encodeChirho typeChirho

instance EncodeChirho Injectivity where
  encodeChirho injectivityChirho = case injectivityChirho of
    NotInjective -> tagChirho 0 []
    Injective flagsChirho -> tagChirho 1 [encodeChirho flagsChirho]

instance EncodeChirho FieldLabel where
  encodeChirho labelChirho =
    encodeChirho (flHasDuplicateRecordFields labelChirho == DuplicateRecordFields)
      <> encodeChirho (flHasFieldSelector labelChirho == FieldSelectors)
      <> encodeChirho (flSelector labelChirho)

instance EncodeChirho CbvMark where
  encodeChirho markChirho = case markChirho of
    MarkedCbv -> tagChirho 0 []
    NotMarkedCbv -> tagChirho 1 []

instance EncodeChirho IfaceIdDetails where
  encodeChirho detailsChirho = case detailsChirho of
    IfVanillaId -> tagChirho 0 []
    IfWorkerLikeId marksChirho -> tagChirho 1 [encodeChirho marksChirho]
    IfRecSelId parentChirho firstChirho naughtyChirho labelChirho ->
      tagChirho 2 [ encodeChirho parentChirho, encodeChirho firstChirho
                  , encodeChirho naughtyChirho, encodeChirho labelChirho ]
    IfDFunId -> tagChirho 3 []

instance EncodeChirho IfaceBang where
  encodeChirho bangChirho = case bangChirho of
    IfNoBang -> tagChirho 0 []
    IfStrict -> tagChirho 1 []
    IfUnpack -> tagChirho 2 []
    IfUnpackCo coercionChirho -> tagChirho 3 [encodeChirho coercionChirho]

instance EncodeChirho SrcUnpackedness where
  encodeChirho unpackChirho = case unpackChirho of
    SrcUnpack -> tagChirho 0 []
    SrcNoUnpack -> tagChirho 1 []
    NoSrcUnpack -> tagChirho 2 []

instance EncodeChirho SrcStrictness where
  encodeChirho strictChirho = case strictChirho of
    SrcLazy -> tagChirho 0 []
    SrcStrict -> tagChirho 1 []
    NoSrcStrict -> tagChirho 2 []

instance EncodeChirho IfaceSrcBang where
  encodeChirho (IfSrcBang unpackChirho strictChirho) =
    encodeChirho unpackChirho <> encodeChirho strictChirho

instance EncodeChirho IfaceConDecl where
  encodeChirho conChirho = mconcat
    [ encodeChirho (ifConName conChirho)
    , encodeChirho (ifConWrapper conChirho)
    , encodeChirho (ifConInfix conChirho)
    , encodeChirho (ifConExTCvs conChirho)
    , encodeChirho (ifConUserTvBinders conChirho)
    , encodeChirho (ifConEqSpec conChirho)
    , encodeChirho (ifConCtxt conChirho)
    , encodeChirho (ifConArgTys conChirho)
    , encodeChirho (ifConFields conChirho)
    , encodeChirho (ifConStricts conChirho)
    , encodeChirho (ifConSrcStricts conChirho)
    ]

instance EncodeChirho IfaceConDecls where
  encodeChirho consChirho = case consChirho of
    IfAbstractTyCon -> tagChirho 0 []
    IfDataTyCon typeDataChirho listChirho ->
      tagChirho 1 [encodeChirho typeDataChirho, encodeChirho listChirho]
    IfNewTyCon conChirho -> tagChirho 2 [encodeChirho conChirho]

instance EncodeChirho IfaceTyConParent where
  encodeChirho parentChirho = case parentChirho of
    IfNoParent -> tagChirho 0 []
    IfDataInstance axiomChirho familyChirho argumentsChirho ->
      tagChirho 1 [encodeChirho axiomChirho, encodeChirho familyChirho, encodeChirho argumentsChirho]

instance EncodeChirho IfaceAxBranch where
  encodeChirho branchChirho = mconcat
    [ encodeChirho (ifaxbTyVars branchChirho)
    , encodeChirho (ifaxbEtaTyVars branchChirho)
    , encodeChirho (ifaxbCoVars branchChirho)
    , encodeChirho (ifaxbLHS branchChirho)
    , encodeChirho (ifaxbRoles branchChirho)
    , encodeChirho (ifaxbRHS branchChirho)
    , encodeChirho (ifaxbIncomps branchChirho)
    ]

instance EncodeChirho IfaceFamTyConFlav where
  encodeChirho flavourChirho = case flavourChirho of
    IfaceDataFamilyTyCon -> tagChirho 0 []
    IfaceOpenSynFamilyTyCon -> tagChirho 1 []
    IfaceClosedSynFamilyTyCon branchesChirho -> tagChirho 2 [encodeChirho branchesChirho]
    IfaceAbstractClosedSynFamilyTyCon -> tagChirho 3 []
    IfaceBuiltInSynFamTyCon -> tagChirho 4 []

instance EncodeChirho (DefMethSpec IfaceType) where
  encodeChirho specChirho = case specChirho of
    VanillaDM -> tagChirho 0 []
    GenericDM typeChirho -> tagChirho 1 [encodeChirho typeChirho]

instance EncodeChirho IfaceClassOp where
  encodeChirho (IfaceClassOp nameChirho typeChirho defaultChirho) =
    encodeChirho nameChirho <> encodeChirho typeChirho <> encodeChirho defaultChirho

instance EncodeChirho IfaceAT where
  encodeChirho (IfaceAT familyChirho defaultChirho) =
    encodeChirho familyChirho <> encodeChirho defaultChirho

instance EncodeChirho IfaceBooleanFormula where
  encodeChirho formulaChirho = case formulaChirho of
    IfVar nameChirho -> tagChirho 0 [encodeChirho nameChirho]
    IfAnd partsChirho -> tagChirho 1 [encodeChirho partsChirho]
    IfOr partsChirho -> tagChirho 2 [encodeChirho partsChirho]
    IfParens innerChirho -> tagChirho 3 [encodeChirho innerChirho]

instance EncodeChirho IfaceClassBody where
  encodeChirho bodyChirho = case bodyChirho of
    IfAbstractClass -> tagChirho 0 []
    IfConcreteClass contextChirho familiesChirho methodsChirho minimalChirho unaryChirho ->
      tagChirho 1 [ encodeChirho contextChirho, encodeChirho familiesChirho
                  , encodeChirho methodsChirho, encodeChirho minimalChirho
                  , encodeChirho unaryChirho ]

instance EncodeChirho IfaceDecl where
  encodeChirho declChirho = case declChirho of
    IfaceId nameChirho typeChirho detailsChirho _ ->
      tagChirho 0 [encodeChirho nameChirho, encodeChirho typeChirho, encodeChirho detailsChirho]
    IfaceData {} -> tagChirho 1
      [ encodeChirho (ifName declChirho), encodeChirho (ifBinders declChirho)
      , encodeChirho (ifResKind declChirho), encodeChirho (ifCType declChirho)
      , encodeChirho (ifRoles declChirho), encodeChirho (ifCtxt declChirho)
      , encodeChirho (ifCons declChirho), encodeChirho (ifGadtSyntax declChirho)
      , encodeChirho (ifParent declChirho) ]
    IfaceSynonym {} -> tagChirho 2
      [ encodeChirho (ifName declChirho), encodeChirho (ifRoles declChirho)
      , encodeChirho (ifBinders declChirho), encodeChirho (ifResKind declChirho)
      , encodeChirho (ifSynRhs declChirho) ]
    IfaceFamily {} -> tagChirho 3
      [ encodeChirho (ifName declChirho), encodeChirho (ifResVar declChirho)
      , encodeChirho (ifBinders declChirho), encodeChirho (ifResKind declChirho)
      , encodeChirho (ifFamFlav declChirho), encodeChirho (ifFamInj declChirho) ]
    IfaceClass {} -> tagChirho 4
      [ encodeChirho (ifName declChirho), encodeChirho (ifRoles declChirho)
      , encodeChirho (ifBinders declChirho), encodeChirho (ifFDs declChirho)
      , encodeChirho (ifBody declChirho) ]
    IfaceAxiom {} -> tagChirho 5
      [ encodeChirho (ifName declChirho), encodeChirho (ifTyCon declChirho)
      , encodeChirho (ifRole declChirho), encodeChirho (ifAxBranches declChirho) ]
    IfacePatSyn {} -> tagChirho 6
      [ encodeChirho (ifName declChirho), encodeChirho (ifPatIsInfix declChirho)
      , encodeChirho (ifPatMatcher declChirho), encodeChirho (ifPatBuilder declChirho)
      , encodeChirho (ifPatUnivBndrs declChirho), encodeChirho (ifPatExBndrs declChirho)
      , encodeChirho (ifPatProvCtxt declChirho), encodeChirho (ifPatReqCtxt declChirho)
      , encodeChirho (ifPatArgs declChirho), encodeChirho (ifPatTy declChirho)
      , encodeChirho (ifFieldLabels declChirho) ]

instance EncodeChirho IsOrphan where
  encodeChirho orphanChirho = case orphanChirho of
    IsOrphan -> tagChirho 0 []
    NotOrphan occChirho -> tagChirho 1 [encodeChirho occChirho]

instance EncodeChirho OverlapMode where
  encodeChirho modeChirho = case modeChirho of
    NoOverlap sourceChirho -> tagChirho 0 [encodeChirho sourceChirho]
    Overlappable sourceChirho -> tagChirho 1 [encodeChirho sourceChirho]
    Overlapping sourceChirho -> tagChirho 2 [encodeChirho sourceChirho]
    Overlaps sourceChirho -> tagChirho 3 [encodeChirho sourceChirho]
    Incoherent sourceChirho -> tagChirho 4 [encodeChirho sourceChirho]
    NonCanonical sourceChirho -> tagChirho 5 [encodeChirho sourceChirho]

instance EncodeChirho OverlapFlag where
  encodeChirho flagChirho =
    encodeChirho (overlapMode flagChirho) <> encodeChirho (isSafeOverlap flagChirho)

instance EncodeChirho IfaceClsInst where
  encodeChirho instanceChirho = mconcat
    [ encodeChirho (ifInstCls instanceChirho)
    , encodeChirho (ifInstTys instanceChirho)
    , encodeChirho (ifDFun instanceChirho)
    , encodeChirho (ifOFlag instanceChirho)
    , encodeChirho (ifInstOrph instanceChirho)
    , encodeChirho (ifInstWarn instanceChirho)
    ]

instance EncodeChirho IfaceFamInst where
  encodeChirho instanceChirho = mconcat
    [ encodeChirho (ifFamInstFam instanceChirho)
    , encodeChirho (ifFamInstTys instanceChirho)
    , encodeChirho (ifFamInstAxiom instanceChirho)
    , encodeChirho (ifFamInstOrph instanceChirho)
    ]

instance EncodeChirho IfaceStringLiteral where
  encodeChirho (IfStringLiteral sourceChirho textChirho) =
    encodeChirho sourceChirho <> encodeChirho textChirho

instance EncodeChirho WarningCategory where
  encodeChirho (WarningCategory textChirho) = encodeChirho textChirho

instance EncodeChirho IfaceWarningTxt where
  encodeChirho warningChirho = case warningChirho of
    IfWarningTxt categoryChirho sourceChirho textsChirho ->
      tagChirho 0 [encodeChirho categoryChirho, encodeChirho sourceChirho, encodeChirho textsChirho]
    IfDeprecatedTxt sourceChirho textsChirho ->
      tagChirho 1 [encodeChirho sourceChirho, encodeChirho textsChirho]

instance EncodeChirho IfaceWarnings where
  encodeChirho warningsChirho = case warningsChirho of
    IfWarnAll textChirho -> tagChirho 0 [encodeChirho textChirho]
    IfWarnSome declarationsChirho exportsChirho ->
      tagChirho 1 [encodeChirho declarationsChirho, encodeChirho exportsChirho]

instance EncodeChirho IfaceDefault where
  encodeChirho defaultChirho = mconcat
    [ encodeChirho (ifDefaultCls defaultChirho)
    , encodeChirho (ifDefaultTys defaultChirho)
    , encodeChirho (ifDefaultWarn defaultChirho)
    ]

instance EncodeChirho IfaceCompleteMatch where
  encodeChirho (IfaceCompleteMatch constructorsChirho typeChirho) =
    encodeChirho constructorsChirho <> encodeChirho typeChirho
