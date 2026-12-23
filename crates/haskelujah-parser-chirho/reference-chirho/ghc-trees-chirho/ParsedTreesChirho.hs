{-# LANGUAGE GHC2021 #-}
{-# LANGUAGE BlockArguments #-}
{-# LANGUAGE LambdaCase #-}
{-# LANGUAGE RankNTypes #-}
-- For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

-- What GHC's own parser makes of source files, for our parser to be compared with.
--
-- > ParsedTreesChirho <libdir> sources <folder for preprocessed copies> < list of files > table
--
-- writes a line for each file, its fields between tabs: the file, the file that was parsed
-- (a copy, when GHC preprocessed it), the extensions that were on, and the answer: `ok` with
-- the digests of the tree without and with places, `refused` with the code and the place of
-- each error, or `skipped` with why.
--
-- > ParsedTreesChirho <libdir> tree <file> <extension>…
-- > ParsedTreesChirho <libdir> places <file> <extension>…
--
-- write out the tree itself, a node to a line, without and with the places of the nodes. The
-- file is one that `sources` says was parsed, with the extensions it says were on.
--
-- The tree leaves out what this project's tree leaves out: annotations for exact printing,
-- source spellings of literals and documentation comments. The other half of the comparison,
-- which writes our tree in the same form, is `tests/ghc_trees_chirho/shape_chirho.rs`.
-- workflow: next-pipeline-chirho/front-end-chirho/parse-chirho (comparing with GHC)
--
-- Build it with the GHC whose parser is wanted:
--
-- > ghc -O -package ghc -package ghc-boot-th ParsedTreesChirho.hs
--
-- `<libdir>` is what `ghc --print-libdir` prints.
module Main (main) where

import Control.Exception (SomeException, evaluate, try)
import Control.Monad (forM_)
import Control.Monad.IO.Class (liftIO)
import Data.Bits (xor)
import Data.ByteString qualified as BS
import Data.ByteString.Builder (Builder)
import Data.ByteString.Builder qualified as B
import Data.ByteString.Lazy qualified as BL
import Data.Data
import Data.Foldable (toList)
import Data.List (intercalate, isInfixOf)
import Data.List.NonEmpty (NonEmpty)
import Data.Map.Lazy qualified as Map
import Data.Maybe (listToMaybe)
import Data.Ratio (denominator, numerator)
import Data.Set qualified as Set
import Data.Word (Word64)
import GHC hiding (Module)
import GHC.Data.EnumSet qualified as EnumSet
import GHC.Data.FastString (FastString, mkFastString, unpackFS)
import GHC.Data.Strict qualified as Strict
import GHC.Data.StringBuffer (hGetStringBuffer, len, lexemeToString)
import GHC.Driver.Config.Parser (initParserOpts)
import GHC.Driver.Env (hsc_dflags, hsc_logger, hsc_tmpfs)
import GHC.Driver.Pipeline (preprocess)
import GHC.Parser (parseModuleNoHaddock)
import GHC.Parser.Lexer (ParseResult (..), getPsErrorMessages, initParserState, unP)
import GHC.Types.Error
import GHC.Types.Name (nameOccName)
import GHC.Types.Name.Occurrence
import GHC.Types.Name.Reader (RdrName (..))
import GHC.Types.SourceText
import GHC.Hs.Extension ()
import GHC.Data.BooleanFormula (BooleanFormula (..))
import Language.Haskell.Syntax.Basic (field_label)
import GHC.Unit.Module.Warnings (InWarningCategory (..), WarningCategory (..))
import GHC.Types.SrcLoc
import GHC.Utils.TmpFs (cleanTempFiles)
import Numeric (showHex)
import System.Directory (copyFile)
import System.Environment (getArgs)
import System.IO

main :: IO ()
main = do
  hSetEncoding stdin utf8
  hSetEncoding stdout utf8
  getArgs >>= \case
    [libdirChirho, "sources", copiesChirho] -> do
      filesChirho <- lines <$> getContents
      sessionChirho libdirChirho \envChirho ->
        forM_ (zip [0 :: Int ..] filesChirho) \(numberChirho, fileChirho) -> do
          resultChirho <- try (rowChirho envChirho copiesChirho numberChirho fileChirho)
          putStrLn . intercalate "\t" . (fileChirho :) $ case resultChirho of
            Right fieldsChirho -> fieldsChirho
            Left errorChirho -> skippedChirho (oneLineChirho (show (errorChirho :: SomeException)))
          hFlush stdout
    libdirChirho : "tree" : fileChirho : wordsChirho -> writtenChirho libdirChirho False fileChirho wordsChirho
    libdirChirho : "places" : fileChirho : wordsChirho -> writtenChirho libdirChirho True fileChirho wordsChirho
    _ -> error "usage: <libdir> (sources <folder> | tree <file> <extension>… | places <file> <extension>…)"
  where
    oneLineChirho = unwords . words . take 200
    writtenChirho libdirChirho placesChirho fileChirho wordsChirho =
      sessionChirho libdirChirho \envChirho -> do
        let extensionsChirho = EnumSet.fromList [found | found <- [minBound ..], show found `elem` wordsChirho]
        parsedFileChirho (hsc_dflags envChirho) {extensionFlags = extensionsChirho} fileChirho fileChirho >>= \case
          Right treeChirho ->
            B.hPutBuilder stdout (shapeChirho (if placesChirho then Just (placeOfChirho treeChirho) else Nothing) 0 "" treeChirho)
          Left codesChirho -> putStrLn ("refused " ++ codesChirho)

sessionChirho :: FilePath -> (HscEnv -> IO a) -> IO a
sessionChirho libdirChirho actChirho = runGhc (Just libdirChirho) do
  flagsChirho <- getSessionDynFlags
  _ <- setSessionDynFlags flagsChirho {ghcLink = NoLink, verbosity = 0}
  envChirho <- getSession
  liftIO (actChirho envChirho)

skippedChirho :: String -> [String]
skippedChirho whyChirho = ["", "", "skipped " ++ whyChirho]

rowChirho :: HscEnv -> FilePath -> Int -> FilePath -> IO [String]
rowChirho envChirho copiesChirho numberChirho fileChirho = do
  bytesChirho <- BS.readFile fileChirho
  let runsProgramsChirho = "-pgm" `isInfixOf` map (toEnum . fromEnum) (BS.unpack bytesChirho)
  if runsProgramsChirho
    then pure (skippedChirho "names a program of its own to run")
    else
      parsedChirho envChirho fileChirho >>= \case
        Left whyChirho -> pure (skippedChirho whyChirho)
        Right (readChirho, extensionsChirho, resultChirho) -> do
          keptChirho <-
            if readChirho == fileChirho
              then pure fileChirho
              else do
                let copyChirho = copiesChirho ++ "/" ++ show numberChirho ++ ".hs"
                copyChirho <$ copyFile readChirho copyChirho
          verdictChirho <- case resultChirho of
            Right treeChirho -> do
              let digestOfChirho placesChirho =
                    evaluate (fnvChirho (B.toLazyByteString (shapeChirho placesChirho 0 "" treeChirho)))
              digestsChirho <- mapM digestOfChirho [Nothing, Just (placeOfChirho treeChirho)]
              pure ("ok" : [showHex digestChirho "" | digestChirho <- digestsChirho])
            Left codesChirho -> pure ["refused", codesChirho]
          cleanTempFiles (hsc_logger envChirho) (hsc_tmpfs envChirho)
          pure [keptChirho, unwords extensionsChirho, unwords verdictChirho]

type TreeChirho = Located (HsModule GhcPs)

-- | The file that was read, the extensions it was read with, and the tree or the errors.
parsedChirho :: HscEnv -> FilePath -> IO (Either String (FilePath, [String], Either String TreeChirho))
parsedChirho envChirho fileChirho =
  preprocess envChirho fileChirho Nothing Nothing >>= \case
    Left _ -> pure (Left "its options are refused")
    Right (flagsChirho, readChirho) -> do
      resultChirho <- parsedFileChirho flagsChirho fileChirho readChirho
      pure (Right (readChirho, map show (EnumSet.toList (extensionFlags flagsChirho)), resultChirho))

-- | The tree of a file as it stands, or the errors. The name is for the places.
parsedFileChirho :: DynFlags -> FilePath -> FilePath -> IO (Either String TreeChirho)
parsedFileChirho flagsChirho nameChirho readChirho = do
  bufferChirho <- hGetStringBuffer readChirho
  let startChirho = mkRealSrcLoc (mkFastString nameChirho) 1 1
      stateChirho = initParserState (initParserOpts flagsChirho) bufferChirho startChirho
      -- The lexer says only the line and the column of an error, which is enough where no
      -- pragma in the file sets them.
      charactersChirho = lexemeToString bufferChirho (len bufferChirho)
      offsetsChirho = Map.fromList (zip (scanl advanceSrcLoc startChirho charactersChirho) [0 ..])
      codesChirho = unwords . map oneChirho . toList . getMessages . getPsErrorMessages
      oneChirho messageChirho =
        maybe "?" (show . diagnosticCodeNumber) (diagnosticCode (errMsgDiagnostic messageChirho))
          ++ "@"
          ++ placeChirho (`Map.lookup` offsetsChirho) (errMsgSpan messageChirho)
  pure case unP parseModuleNoHaddock stateChirho of
    POk endChirho treeChirho
      | isEmptyMessages (getPsErrorMessages endChirho) -> Right treeChirho
      | otherwise -> Left (codesChirho endChirho)
    PFailed endChirho -> Left (codesChirho endChirho)

-- | Where the spans of a tree are. Now and then GHC has lost where a node is in the file and
-- kept its line and column: then the nearest part of the tree on the same line tells.
placeOfChirho :: TreeChirho -> SrcSpan -> String
placeOfChirho treeChirho = placeChirho \locChirho ->
  listToMaybe
    [ offsetChirho + srcLocCol locChirho - srcLocCol nearChirho
    | Just (nearChirho, offsetChirho) <- [Map.lookupGE locChirho knownChirho, Map.lookupLE locChirho knownChirho]
    , srcLocFile nearChirho == srcLocFile locChirho
    , srcLocLine nearChirho == srcLocLine locChirho
    ]
  where
    knownChirho = Map.fromList (offsetsChirho treeChirho)
    offsetsChirho :: forall a. Data a => a -> [(RealSrcLoc, Int)]
    offsetsChirho nodeChirho = case cast nodeChirho of
      Just (RealSrcSpan spanOfChirho (Strict.Just (BufSpan (BufPos fromChirho) (BufPos toChirho)))) ->
        [(realSrcSpanStart spanOfChirho, fromChirho), (realSrcSpanEnd spanOfChirho, toChirho)]
      Just _ -> []
      Nothing -> concat (gmapQ offsetsChirho nodeChirho)

-- | Where a span is, in characters; the file itself is the place of its module.
placeChirho :: (RealSrcLoc -> Maybe Int) -> SrcSpan -> String
placeChirho offsetChirho = \case
  RealSrcSpan _ (Strict.Just (BufSpan (BufPos fromChirho) (BufPos toChirho))) -> rangeChirho fromChirho toChirho
  RealSrcSpan spanOfChirho _
    | not (isFileChirho spanOfChirho)
    , Just fromChirho <- offsetChirho (realSrcSpanStart spanOfChirho)
    , Just toChirho <- offsetChirho (realSrcSpanEnd spanOfChirho) ->
        rangeChirho fromChirho toChirho
  _ -> "?"
  where
    isFileChirho spanOfChirho = srcSpanEndLine spanOfChirho == 1 && srcSpanEndCol spanOfChirho == 1
    rangeChirho fromChirho toChirho = show (fromChirho :: Int) ++ "-" ++ show (toChirho :: Int)

-- | FNV-1a.
fnvChirho :: BL.ByteString -> Word64
fnvChirho = BL.foldl' (\hashChirho byteChirho -> (hashChirho `xor` fromIntegral byteChirho) * 0x100000001b3) 0xcbf29ce484222325

-- | A node on a line of its own, indented by its depth, and what it is made of below it. A
-- hundred levels down the indentation begins anew, for sources that nest by thousands.
shapeChirho :: forall a. Data a => Maybe (SrcSpan -> String) -> Int -> String -> a -> Builder
shapeChirho placesChirho = goChirho
  where
    goChirho :: forall b. Data b => Int -> String -> b -> Builder
    goChirho depthChirho whereChirho =
      constructorChirho
        `listChirho` itemsNodeChirho
        `nonEmptyChirho` (itemsNodeChirho . toList)
        `locatedChirho` (\(L annotationChirho nodeChirho) -> goChirho depthChirho (atChirho annotationChirho) nodeChirho)
        `caseChirho` (lineChirho . rdrNameChirho)
        `caseChirho` (lineChirho . textChirho . unpackFS :: FastString -> Builder)
        `caseChirho` (lineChirho . moduleNameString)
        `caseChirho` (lineChirho . textChirho . map (toEnum . fromEnum) . BS.unpack)
        `caseChirho` (lineChirho . fractionChirho)
        `caseChirho` (lineChirho . textChirho . unpackFS . sl_fs)
        -- Our tree does not say where the lines of a warning are, nor the parts of a formula.
        `caseChirho` (\nodeChirho -> goChirho depthChirho "" (hsDocString (nodeChirho :: WithHsDocIdentifiers StringLiteral GhcPs)))
        `caseChirho` (\(codeChirho :: Char) -> lineChirho (quotedChirho [codeChirho]))
        `caseChirho` (\(InWarningCategory _ _ (L _ (WarningCategory nameChirho))) -> goChirho depthChirho "" nameChirho)
        `caseChirho` (itemsNodeChirho . derivedChirho)
        `caseChirho` (\(FieldLabelStrings fieldsChirho :: FieldLabelStrings GhcPs) -> itemsNodeChirho (toList fieldsChirho))
        `caseChirho` (\(DotFieldOcc _ (L _ labelChirho) :: DotFieldOcc GhcPs) -> goChirho depthChirho whereChirho (field_label labelChirho))
        `caseChirho` ( \(formulaChirho :: BooleanFormula GhcPs) -> case formulaChirho of
                         Parens (L _ innerChirho) -> goChirho depthChirho whereChirho innerChirho
                         And partsChirho -> lineChirho "And" <> goChirho (depthChirho + 1) "" (map unLoc partsChirho)
                         Or partsChirho -> lineChirho "Or" <> goChirho (depthChirho + 1) "" (map unLoc partsChirho)
                         _ -> constructorChirho formulaChirho
                     )
        `caseChirho` ( \case
                         NotLevelled -> lineChirho "NotLevelled"
                         LevelStylePre levelChirho -> lineChirho (showConstr (toConstr levelChirho))
                         LevelStylePost levelChirho -> lineChirho (showConstr (toConstr levelChirho))
                     )
      where
        lineChirho headChirho =
          B.string7 (replicate (depthChirho `mod` 100) ' ')
            <> B.stringUtf8 headChirho
            <> B.string7 whereChirho
            <> B.char7 '\n'
        derivedChirho :: DerivClauseTys GhcPs -> [LHsSigType GhcPs]
        derivedChirho = \case
          DctSingle _ typeChirho -> [typeChirho]
          DctMulti _ typesChirho -> typesChirho
        itemsNodeChirho :: forall c. Data c => [c] -> Builder
        itemsNodeChirho itemsChirho =
          lineChirho ("[" ++ show (length itemsChirho) ++ "]")
            <> foldMap (goChirho (depthChirho + 1) "") itemsChirho
        constructorChirho nodeChirho
          -- Whether a kind is written `*` or `★`, and that a hole is written `_`.
          | headChirho `elem` ["HsStarTy", "HsHole"] = lineChirho headChirho
          -- Nor where the variables of a signature are, but for a constructor's.
          | headChirho `elem` ["HsOuterExplicit", "HsOuterImplicit"]
          , not (null whereChirho) = goChirho depthChirho "" nodeChirho
          | otherwise = lineChirho headChirho <> mconcat (concat (gmapQ childChirho nodeChirho))
          where
            headChirho = showConstr (toConstr nodeChirho)
        -- Two things that only say how the source was written: `deriving C` or
        -- `deriving (C)`, and where the level of an import stands.
        childChirho :: forall c. Data c => c -> [Builder]
        childChirho partChirho
          | silentChirho (typeOf partChirho) = []
          | Just (HsLit _ (HsString _ wordChirho)) <- cast partChirho :: Maybe (HsExpr GhcPs)
          , unpackFS wordChirho == "noExpr" = []
          | isTupleChirho (typeOf partChirho) = concat (gmapQ childChirho partChirho)
          | otherwise = [goChirho (depthChirho + 1) "" partChirho]
    atChirho :: forall l. Data l => l -> String
    atChirho annotationChirho = case placesChirho of
      Nothing -> ""
      Just placeOfSpanChirho -> " @" ++ maybe "?" placeOfSpanChirho (spanChirho annotationChirho)

-- | A function on nodes, except for those of one type.
caseChirho :: (Typeable a, Typeable b) => (a -> q) -> (b -> q) -> a -> q
caseChirho otherChirho thisChirho nodeChirho = maybe (otherChirho nodeChirho) thisChirho (cast nodeChirho)

newtype QueryChirho q a = QueryChirho {runChirho :: a -> q}

listChirho :: Data a => (a -> q) -> (forall b. Data b => [b] -> q) -> a -> q
listChirho otherChirho thisChirho = maybe otherChirho runChirho (dataCast1 (QueryChirho thisChirho))

nonEmptyChirho :: Data a => (a -> q) -> (forall b. Data b => NonEmpty b -> q) -> a -> q
nonEmptyChirho otherChirho thisChirho = maybe otherChirho runChirho (dataCast1 (QueryChirho thisChirho))

locatedChirho :: Data a => (a -> q) -> (forall l b. (Data l, Data b) => GenLocated l b -> q) -> a -> q
locatedChirho otherChirho thisChirho = maybe otherChirho runChirho (dataCast2 (QueryChirho thisChirho))

-- | What stands for the place of a node: a span, or an annotation that has one.
spanChirho :: Data l => l -> Maybe SrcSpan
spanChirho annotationChirho
  | Just foundChirho <- cast annotationChirho = Just foundChirho
  | Just (EpaSpan foundChirho) <- cast annotationChirho :: Maybe EpaLocation = Just foundChirho
  | tyConName (typeRepTyCon (typeOf annotationChirho)) == "EpAnn" =
      case concat (gmapQ (maybe [] pure . cast) annotationChirho) :: [EpaLocation] of
        EpaSpan foundChirho : _ -> Just foundChirho
        _ -> Nothing
  | otherwise = Nothing

-- | Whether a type holds nothing but how the source was spelled.
silentChirho :: TypeRep -> Bool
silentChirho typeChirho
  | nameChirho `Set.member` silentNamesChirho = True
  | nameChirho == "GenLocated" = silentChirho (last argumentsChirho)
  | nameChirho == "WithHsDocIdentifiers" = take 1 (map (tyConName . typeRepTyCon) argumentsChirho) == ["HsDocString"]
  | isTupleChirho typeChirho = all silentChirho argumentsChirho || invisibleChirho
  -- `Just noSyntaxExpr` in a pattern says that its literal is negated.
  | nameChirho == "Maybe" = argumentsChirho /= [typeRep (Proxy @NoExtField)] && all silentChirho argumentsChirho
  | nameChirho == "List" = all silentChirho argumentsChirho
  | otherwise = False
  where
    (constructorChirho, argumentsChirho) = splitTyConApp typeChirho
    nameChirho = tyConName constructorChirho
    -- `InvisPat` says that its variables are specified, which the parser's always are.
    invisibleChirho = map (tyConName . typeRepTyCon) argumentsChirho == ["EpToken", "Specificity"]

isTupleChirho :: TypeRep -> Bool
isTupleChirho typeChirho = case tyConName (typeRepTyCon typeChirho) of
  "Unit" -> True
  'T' : 'u' : 'p' : 'l' : 'e' : _ -> True
  '(' : _ -> True
  _ -> False

silentNamesChirho :: Set.Set String
silentNamesChirho =
  Set.fromList
    [ "NoExtField", "SourceText", "SrcSpan", "EpaLocation'", "EpAnn", "EpToken", "EpUniToken"
    , "EpLayout", "EpArrowOrColon", "EpLinear", "EpAnnComments", "EpAnnHsCase", "EpAnnImportDecl"
    , "EpAnnLam", "EpAnnLevel", "EpAnnSumPat", "ActivationAnn", "AnnArithSeq", "AnnClassDecl"
    , "AnnClsInstDecl", "AnnConDeclGADT", "AnnConDeclH98", "AnnContext", "AnnDataDefn"
    , "AnnExplicitSum", "AnnFamilyDecl", "AnnFieldLabel", "AnnFunRhs", "AnnList", "AnnListItem"
    , "AnnParen", "AnnPragma", "AnnProjection", "AnnPSB", "AnnSig", "AnnSortKey", "AnnSpecSig"
    , "AnnSynDecl", "AnnTransStmt", "AnnTyVarBndr", "AnnsIf", "AnnsModule", "BracketAnn"
    , "DocDecl", "GrhsAnn", "HsRuleAnn", "HsRuleBndrsAnn", "IEThingWithAnns", "IsUnicodeSyntax", "TrailingAnn"
    ]

rdrNameChirho :: RdrName -> String
rdrNameChirho = \case
  Unqual occChirho -> occNameChirho occChirho
  Qual moduleChirho occChirho -> moduleNameString moduleChirho ++ "." ++ occNameChirho occChirho
  Orig moduleChirho occChirho -> "Exact(" ++ moduleNameString (moduleName moduleChirho) ++ "." ++ occNameChirho occChirho ++ ")"
  Exact nameChirho
    | isExternalName nameChirho ->
        "Exact(" ++ moduleNameString (moduleName (nameModule nameChirho)) ++ "." ++ occNameChirho (nameOccName nameChirho) ++ ")"
    | otherwise -> "Exact(" ++ occNameChirho (nameOccName nameChirho) ++ ")"

occNameChirho :: OccName -> String
occNameChirho occChirho = occNameString occChirho ++ "{" ++ spaceChirho (occNameSpace occChirho) ++ "}"
  where
    spaceChirho space
      | isTvNameSpace space = "tv"
      | isTcClsNameSpace space = "tc"
      | isDataConNameSpace space = "d"
      | isFieldNameSpace space = "fld"
      | otherwise = "v"

-- | The text of a literal. Our tree prints a surrogate in one as the replacement character.
textChirho :: String -> String
textChirho = quotedChirho . map (\cChirho -> if cChirho >= '\xD800' && cChirho <= '\xDFFF' then '\xFFFD' else cChirho)

-- | Characters, those outside printable ASCII by their numbers.
quotedChirho :: String -> String
quotedChirho charactersChirho = '"' : concatMap characterChirho charactersChirho ++ "\""
  where
    characterChirho cChirho
      | cChirho `elem` ("\"\\" :: String) || cChirho < ' ' || cChirho > '~' = "\\" ++ show (fromEnum cChirho) ++ ";"
      | otherwise = [cChirho]

fractionChirho :: FractionalLit -> String
fractionChirho literalChirho =
  unwords
    [ "FL"
    , show (fl_neg literalChirho)
    , show (numerator (fl_signi literalChirho)) ++ "/" ++ show (denominator (fl_signi literalChirho))
    , show (fl_exp literalChirho)
    , show (fl_exp_base literalChirho)
    ]
