-- For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

{-# LANGUAGE GADTs #-}
{-# LANGUAGE LambdaCase #-}

-- | Runs the solver's cases with GHC's own solver, and writes down what became of them. The
-- Rust test runs the same cases and says the same lines. In this directory:
--
-- > ghc -package ghc -package containers SolverOracleChirho.hs -outputdir /tmp/oracle -o /tmp/solver-oracle
-- > /tmp/solver-oracle "$(ghc --print-libdir)"
--
-- workflow: next-pipeline-chirho/front-end-chirho/constraint-solver-chirho
module Main (main) where

import Control.Monad (forM, forM_, unless)
import Data.Char (isSpace)
import Data.IORef
import Data.List (intercalate, isPrefixOf, nub, sortOn, stripPrefix)
import Data.Maybe (mapMaybe)
import System.Environment (getArgs)
import GHC.IO.Encoding (setLocaleEncoding)
import System.IO (BufferMode (..), hSetBuffering, stdout, utf8)

import GHC
import GHC.Core
import GHC.Core.Class (classTyCon)
import GHC.Core.ConLike (ConLike (..))
import GHC.Core.TyCo.Rep
import GHC.Core.TyCon
import GHC.Core.Type
import GHC.Builtin.Types (justDataCon, unitTy)
import GHC.Builtin.Uniques (mkBuiltinUnique)
import GHC.Data.Bag (bagToList)
import GHC.Data.FastString (fsLit, unpackFS)
import GHC.Data.StringBuffer (stringToStringBuffer)
import GHC.Driver.Config.Parser (initParserOpts)
import GHC.Driver.Env (hscSetFlags, hsc_dflags, hsc_logger)
import GHC.Driver.Session
import GHC.Parser (parseType)
import GHC.Parser.Lexer (P (..), ParseResult (..), initParserState)
import GHC.Rename.HsType (rnLHsType)
import GHC.Rename.Utils (bindLocalNames)
import GHC.Tc.Errors.Types (HsDocContext (..))
import GHC.Tc.Gen.HsType
import GHC.Tc.Solver
import GHC.Tc.Types
import GHC.Tc.Types.Evidence
import GHC.Tc.Types.Origin
import GHC.Tc.Utils.Concrete (hasFixedRuntimeRep, hasFixedRuntimeRep_syntactic)
import GHC.Tc.Utils.Env (tcExtendNameTyVarEnv)
import GHC.Tc.Utils.Instantiate (topSkolemise)
import GHC.Tc.Utils.Monad
import GHC.Tc.Utils.TcMType
import GHC.Tc.Utils.TcType
import GHC.Tc.Utils.Unify
import GHC.Tc.Zonk.TcType (zonkTcType)
import GHC.Types.Basic (TopLevelFlag (..))
import GHC.Types.Error
import GHC.Types.Id.Info (IdDetails (..))
import GHC.Types.Literal (Literal (..))
import GHC.Types.Name
import GHC.Types.Name.Reader (mkRdrUnqual)
import GHC.Types.SrcLoc
import GHC.Types.Var
import GHC.Types.Var.Env
import GHC.Types.Var.Set
import GHC.Utils.Outputable (defaultSDocContext, ppr, renderWithContext)

-- * The cases

data CaseChirho = CaseChirho { titleChirho :: String, flagsChirho :: [String], itemsChirho :: [ItemChirho] }

-- | A line, its number, and the lines indented below it.
data ItemChirho = ItemChirho { placeChirho :: Int, textChirho :: String, belowChirho :: [ItemChirho] }

-- | The imports, the extensions of every case, and the cases.
readCasesChirho :: String -> ([String], [String], [CaseChirho])
readCasesChirho sourceChirho = (mapMaybe (stripPrefix "import ") headsChirho, concatMap withsChirho headsChirho, goChirho restChirho)
  where
    numberedChirho = [ (nChirho, lChirho) | (nChirho, lChirho) <- zip [1 ..] (lines sourceChirho), not (all isSpace lChirho), not ("--" `isPrefixOf` lChirho) ]
    (beforeChirho, restChirho) = break (isPrefixOf "# " . snd) numberedChirho
    headsChirho = map snd beforeChirho
    goChirho [] = []
    goChirho ((_, headerChirho) : moreChirho) =
      let (bodyChirho, othersChirho) = break (isPrefixOf "# " . snd) moreChirho
          (settingsChirho, entriesChirho) = span (isPrefixOf "with " . snd) bodyChirho
      in CaseChirho (drop 2 headerChirho) (concatMap (withsChirho . snd) settingsChirho) (treeChirho entriesChirho) : goChirho othersChirho

withsChirho :: String -> [String]
withsChirho lineChirho = maybe [] words (stripPrefix "with " lineChirho)

treeChirho :: [(Int, String)] -> [ItemChirho]
treeChirho [] = []
treeChirho ((nChirho, lChirho) : moreChirho) = ItemChirho nChirho (dropWhile isSpace lChirho) (treeChirho innerChirho) : treeChirho othersChirho
  where
    depthChirho = length . takeWhile isSpace
    (innerChirho, othersChirho) = span ((> depthChirho lChirho) . depthChirho . snd) moreChirho

-- * Running a case

type ScopeChirho = [(Name, TcTyVar)]

-- | What to print once the case is over, and the evidence known by then.
data OutChirho = OutChirho { reportChirho :: IORef [TcM String], evidenceChirho :: IORef [TcEvBinds] }

main :: IO ()
main = do
  setLocaleEncoding utf8
  hSetBuffering stdout LineBuffering
  [libdirChirho] <- getArgs
  commonChirho <- readFile "common-chirho.txt"
  let (importsChirho, alwaysChirho, _) = readCasesChirho commonChirho
  runGhc (Just libdirChirho) $ do
    sessionChirho <- getSessionDynFlags
    _ <- setSessionDynFlags sessionChirho { ghcLink = NoLink, backend = noBackend }
    targetChirho <- guessTarget "DeclsChirho.hs" Nothing Nothing
    setTargets [targetChirho]
    _ <- load LoadAllTargets
    setContext [ IIDecl (simpleImportDecl (mkModuleName nameChirho)) | nameChirho <- importsChirho ]
    envChirho <- getSession
    liftIO $ forM_ topicsChirho $ \topicChirho -> do
      sourceChirho <- readFile ("cases-chirho/" ++ topicChirho ++ "-chirho.txt")
      let (_, _, casesChirho) = readCasesChirho sourceChirho
      answersChirho <- forM casesChirho $ \oneChirho -> do
        hereChirho <- withFlagsChirho (alwaysChirho ++ flagsChirho oneChirho) envChirho
        printedChirho <- runCaseChirho hereChirho oneChirho
        pure (unlines (("# " ++ titleChirho oneChirho) : printedChirho))
      writeFile ("answers-chirho/" ++ topicChirho ++ "-chirho.txt") (intercalate "\n" (headingChirho : answersChirho))
      putStrLn (topicChirho ++ ": " ++ show (length casesChirho) ++ " cases")

-- | The files with cases, and those for the answers.
topicsChirho :: [String]
topicsChirho = ["classes", "equalities", "representations", "types"]

headingChirho :: String
headingChirho = unlines
  [ "-- For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)"
  , ""
  , "-- Written by SolverOracleChirho.hs with GHC's solver from the cases of the same name."
  ]

withFlagsChirho :: [String] -> HscEnv -> IO HscEnv
withFlagsChirho namesChirho envChirho = do
  (sessionChirho, leftChirho, _) <- parseDynamicFlagsCmdLine (hsc_logger envChirho) (hsc_dflags envChirho) (map noLoc (map optionChirho namesChirho ++ ["-Wall", "-Wredundant-constraints"]))
  unless (null leftChirho) $ error ("unknown flags: " ++ unwords (map unLoc leftChirho))
  pure (hscSetFlags sessionChirho envChirho)
  where
    optionChirho nameChirho | "-" `isPrefixOf` nameChirho = nameChirho | otherwise = "-X" ++ nameChirho

runCaseChirho :: HscEnv -> CaseChirho -> IO [String]
runCaseChirho envChirho oneChirho = do
  printedChirho <- newIORef []
  (messagesChirho, _) <- runTcInteractive envChirho $ do
    outChirho <- OutChirho <$> newTcRef [] <*> newTcRef []
    (_, wantedChirho) <- captureTopConstraints (blockChirho outChirho [] (itemsChirho oneChirho))
    bindsChirho <- simplifyTop wantedChirho
    updTcRef (evidenceChirho outChirho) (EvBinds bindsChirho :)
    reportsChirho <- reverse <$> readTcRef (reportChirho outChirho)
    textsChirho <- sequence reportsChirho
    liftIO (writeIORef printedChirho textsChirho)
  textsChirho <- readIORef printedChirho
  let diagnosticsChirho = nub (sortOn id
        [ (lineChirho, kindChirho, codeChirho)
        | envelopeChirho <- bagToList (getMessages messagesChirho)
        , let kindChirho = case errMsgSeverity envelopeChirho of
                SevError -> "error"
                _ -> "warning"
        , let codeChirho = maybe "none" show (diagnosticCode (errMsgDiagnostic envelopeChirho))
        , let lineChirho = case errMsgSpan envelopeChirho of
                RealSrcSpan rangeChirho _ -> srcSpanStartLine rangeChirho
                _ -> 0
        -- A variable of a case that is not used is no concern of the solver.
        , codeChirho /= "GHC-54180" ])
      firstChirho = case itemsChirho oneChirho of
        entryChirho : _ -> placeChirho entryChirho
        [] -> 0
  pure (textsChirho ++ [ kindChirho ++ " " ++ codeChirho ++ " at " ++ show (lineChirho - firstChirho + 1) | (lineChirho, kindChirho, codeChirho) <- diagnosticsChirho ])

-- | The items, and the scope after them.
blockChirho :: OutChirho -> ScopeChirho -> [ItemChirho] -> TcM ScopeChirho
blockChirho _ scopeChirho [] = pure scopeChirho
blockChirho outChirho scopeChirho (entryChirho : moreChirho) = do
  nextChirho <- setSrcSpan (atChirho entryChirho) (itemChirho outChirho scopeChirho entryChirho)
  blockChirho outChirho nextChirho moreChirho

atChirho :: ItemChirho -> SrcSpan
atChirho entryChirho = realSrcLocSpanChirho (mkRealSrcLoc (fsLit "case") (placeChirho entryChirho) 1)
  where realSrcLocSpanChirho locChirho = RealSrcSpan (GHC.Types.SrcLoc.realSrcLocSpan locChirho) mempty

sayChirho :: OutChirho -> TcM String -> TcM ()
sayChirho outChirho stringChirho = updTcRef (reportChirho outChirho) (stringChirho :)

itemChirho :: OutChirho -> ScopeChirho -> ItemChirho -> TcM ScopeChirho
itemChirho outChirho scopeChirho entryChirho = case break isSpace (textChirho entryChirho) of
  -- A new type variable to solve for.
  ("exists", restChirho) -> do
    let (nameChirho, kindTextChirho) = break isSpace (trimChirho restChirho)
    kindChirho <- case stripPrefix "::" (trimChirho kindTextChirho) of
      Just stringChirho -> readTypeChirho scopeChirho (placeChirho entryChirho) stringChirho
      Nothing -> pure liftedTypeKind
    varChirho <- newFlexiTyVar kindChirho
    localChirho <- newLocalNameChirho nameChirho
    sayChirho outChirho ((\tyChirho -> nameChirho ++ " := " ++ tyChirho) <$> showTypeChirho (mkTyVarTy varChirho))
    pure ((localChirho, varChirho) : scopeChirho)
  ("want", restChirho) -> do
    predChirho <- constraintChirho scopeChirho (placeChirho entryChirho) restChirho
    termChirho <- emitWanted ExprSigOrigin predChirho
    sayChirho outChirho $ do
      bindsChirho <- allBindsChirho outChirho
      ("evidence " ++) <$> showEvidenceChirho bindsChirho termChirho
    pure scopeChirho
  ("skolem", restChirho) -> underChirho restChirho (SigSkol (FunSigCtxt plainNameChirho NoRRC))
  ("signature", restChirho) -> underChirho restChirho (SigSkol (FunSigCtxt plainNameChirho (WantRRC (atChirho entryChirho))))
  ("match", restChirho) -> underChirho restChirho (\_ _ -> PatSkol (RealDataCon justDataCon) CaseAlt)
  -- The two types are to be equal.
  ("unify", restChirho) -> do
    (leftChirho, rightChirho) <- bothChirho restChirho " with "
    _ <- unifyType Nothing leftChirho rightChirho
    pure scopeChirho
  -- The firstChirho type is at least as polymorphic as the second.
  ("sub", restChirho) -> do
    (actualChirho, expectedChirho) <- bothChirho restChirho " <= "
    _ <- tcSubTypeSigma AppOrigin GenSigCtxt actualChirho expectedChirho
    pure scopeChirho
  -- The kind of the type says how its values are represented.
  ("fixed", restChirho) -> do
    tyChirho <- readTypeChirho scopeChirho (placeChirho entryChirho) restChirho
    _ <- hasFixedRuntimeRep (FRRBinder plainNameChirho) tyChirho
    pure scopeChirho
  ("rigid", restChirho) -> do
    tyChirho <- readTypeChirho scopeChirho (placeChirho entryChirho) restChirho
    hasFixedRuntimeRep_syntactic (FRRBinder plainNameChirho) tyChirho
    pure scopeChirho
  -- A value of the type is applied to so many arguments.
  ("apply", restChirho) -> do
    (countChirho, tyChirho) <- countedChirho restChirho
    (_, argumentsChirho, resultChirho) <- matchActualFunTys heraldChirho AppOrigin countChirho tyChirho
    sayChirho outChirho (functionChirho (map scaledThing argumentsChirho) resultChirho)
    pure scopeChirho
  -- A lambda with so many binders has the type, or one that is to be found.
  ("lambda", restChirho) | '?' : countChirho <- trimChirho restChirho -> do
    ((_, partsChirho), tyChirho) <- runInferRho $ \holeChirho ->
      matchExpectedFunTys heraldChirho GenSigCtxt (read countChirho) holeChirho patternsChirho
    sayChirho outChirho (uncurry functionChirho partsChirho)
    sayChirho outChirho (("found " ++) <$> showTypeChirho tyChirho)
    pure scopeChirho
  ("lambda", restChirho) -> do
    (countChirho, tyChirho) <- countedChirho restChirho
    (_, partsChirho) <- matchExpectedFunTys heraldChirho GenSigCtxt countChirho (Check tyChirho) patternsChirho
    sayChirho outChirho (uncurry functionChirho partsChirho)
    pure scopeChirho
  -- A name that is not in scope, or a hole, where a value of the type is wanted.
  ("hole", restChirho) -> do
    let (nameChirho, writtenChirho) = break isSpace (trimChirho restChirho)
    tyChirho <- readTypeChirho scopeChirho (placeChirho entryChirho) writtenChirho
    _ <- emitNewExprHole (mkRdrUnqual (mkVarOcc nameChirho)) tyChirho
    pure scopeChirho
  -- Whether the type can be used at all.
  ("ambiguous", restChirho) -> do
    tyChirho <- readTypeChirho scopeChirho (placeChirho entryChirho) restChirho
    (_, wantedChirho) <- captureConstraints (tcSubTypeAmbiguity GenSigCtxt tyChirho tyChirho)
    simplifyAmbiguityCheck tyChirho wantedChirho
    pure scopeChirho
  -- The type of a binding with a signature that says a part of the context.
  ("partial", restChirho) -> partialChirho restChirho Nothing
  ("extended", restChirho) -> partialChirho restChirho (Just unitTy)
  -- The type of a binding without a signature.
  ("infer", restChirho) -> do
    let (modeChirho, writtenChirho) = break isSpace (trimChirho restChirho)
    bindingChirho (inferModeChirho modeChirho) writtenChirho (const [])
  (wordChirho, _) -> error ("line " ++ show (placeChirho entryChirho) ++ ": what is " ++ wordChirho)
  where
    underChirho stringChirho infoChirho = do
      sigmaChirho <- readTypeChirho scopeChirho (placeChirho entryChirho) (stringChirho ++ " ()")
      skolInfoChirho <- mkSkolemInfo (infoChirho sigmaChirho [])
      (varsChirho, givensChirho, _) <- topSkolemise skolInfoChirho sigmaChirho
        >>= \(_, varsChirho, givensChirho, rhoChirho) -> pure (varsChirho, givensChirho, rhoChirho)
      localsChirho <- forM varsChirho $ \(oldChirho, bndrChirho) -> do
        localChirho <- newLocalNameChirho (getOccString oldChirho)
        pure (localChirho, binderVar bndrChirho)
      (bindsChirho, _) <- checkConstraints (getSkolemInfo skolInfoChirho) (map snd localsChirho) givensChirho $
        blockChirho outChirho (reverse localsChirho ++ scopeChirho) (belowChirho entryChirho)
      updTcRef (evidenceChirho outChirho) (bindsChirho :)
      pure scopeChirho
    countedChirho stringChirho = do
      let (countChirho, writtenChirho) = break isSpace (trimChirho stringChirho)
      tyChirho <- readTypeChirho scopeChirho (placeChirho entryChirho) writtenChirho
      pure (read countChirho, tyChirho)
    partialChirho stringChirho moreChirho = bindingChirho NoRestrictions stringChirho $ \sigmaChirho ->
      let (thetaChirho, tauChirho) = tcSplitPhiTy sigmaChirho
      in [ TISI { sig_inst_sig = TcPartialSig (PSig { psig_name = plainNameChirho, psig_ctxt = GenSigCtxt, psig_loc = noSrcSpan, psig_hs_ty = error "no signature" }), sig_inst_skols = [], sig_inst_theta = thetaChirho
                , sig_inst_tau = tauChirho, sig_inst_wcs = [], sig_inst_wcx = moreChirho } ]
    bindingChirho modeChirho writtenChirho signaturesChirho = do
      (levelChirho, wantedChirho, sigmaChirho) <- pushLevelAndCaptureConstraints $ do
        resultChirho <- newOpenFlexiTyVarTy
        innerChirho <- blockChirho outChirho scopeChirho (belowChirho entryChirho)
        sigmaChirho <- readTypeChirho innerChirho (placeChirho entryChirho) writtenChirho
        _ <- unifyType Nothing (snd (tcSplitPhiTy sigmaChirho)) resultChirho
        pure sigmaChirho
      let tyChirho = snd (tcSplitPhiTy sigmaChirho)
      (varsChirho, givensChirho, bindsChirho, _) <-
        simplifyInfer NotTopLevel levelChirho modeChirho (signaturesChirho sigmaChirho) [(plainNameChirho, tyChirho)] wantedChirho
      updTcRef (evidenceChirho outChirho) (bindsChirho :)
      sayChirho outChirho $ do
        thetaChirho <- mapM (liftZonkM . zonkTcType . idType) givensChirho
        tauChirho <- liftZonkM (zonkTcType tyChirho)
        ("inferred " ++) <$> showTypeChirho (mkInfForAllTys varsChirho (mkPhiTy thetaChirho tauChirho))
      pure scopeChirho
    bothChirho stringChirho separatorChirho = do
      let (leftChirho, rightChirho) = splitAtChirho separatorChirho stringChirho
      (,) <$> readTypeChirho scopeChirho (placeChirho entryChirho) leftChirho <*> readTypeChirho scopeChirho (placeChirho entryChirho) rightChirho

heraldChirho :: ExpectedFunTyOrigin
heraldChirho = ExpectedFunTyLam LamSingle (HsVar noExtField (noLocA (noUserRdr plainNameChirho)))

-- | What a lambda's binders and its body are to be.
patternsChirho :: [ExpPatType] -> ExpRhoType -> TcM ([Type], Type)
patternsChirho bindersChirho resultChirho = (,) <$> mapM oneChirho bindersChirho <*> expTypeToType resultChirho
  where
    oneChirho (ExpFunPatTy argumentChirho) = expTypeToType (scaledThing argumentChirho)
    oneChirho (ExpForAllPatTy binderChirho) = pure (mkTyVarTy (binderVar binderChirho))

functionChirho :: [Type] -> Type -> TcM String
functionChirho argumentsChirho resultChirho = do
  textsChirho <- mapM showTypeChirho argumentsChirho
  stringChirho <- showTypeChirho resultChirho
  pure ("arguments [" ++ intercalate ", " textsChirho ++ "] result " ++ stringChirho)

inferModeChirho :: String -> InferMode
inferModeChirho = \case
  "restricted" -> ApplyMR
  "eager" -> EagerDefaulting
  "general" -> NoRestrictions
  modeChirho -> error ("no such mode: " ++ modeChirho)

plainNameChirho :: Name
plainNameChirho = mkSystemName (mkBuiltinUnique 1) (mkVarOcc "it")

newLocalNameChirho :: String -> TcM Name
newLocalNameChirho stringChirho = newNameAt (mkTyVarOcc stringChirho) noSrcSpan

trimChirho :: String -> String
trimChirho = dropWhile isSpace

splitAtChirho :: String -> String -> (String, String)
splitAtChirho separatorChirho = goChirho []
  where
    goChirho doneChirho restChirho
      | Just afterChirho <- stripPrefix separatorChirho restChirho = (reverse doneChirho, afterChirho)
    goChirho doneChirho (cChirho : restChirho) = goChirho (cChirho : doneChirho) restChirho
    goChirho _ [] = error ("no " ++ show separatorChirho)

-- * Types from text

readTypeChirho :: ScopeChirho -> Int -> String -> TcM Type
readTypeChirho scopeChirho lineChirho stringChirho = elaborateChirho scopeChirho lineChirho stringChirho tcInferLHsTypeKind >>= liftZonkM . zonkTcType . fst

constraintChirho :: ScopeChirho -> Int -> String -> TcM Type
constraintChirho scopeChirho lineChirho stringChirho = elaborateChirho scopeChirho lineChirho stringChirho tcLHsPredType >>= liftZonkM . zonkTcType

elaborateChirho :: ScopeChirho -> Int -> String -> (LHsType GhcRn -> TcM aChirho) -> TcM aChirho
elaborateChirho scopeChirho lineChirho stringChirho checkChirho = do
  sessionChirho <- getDynFlags
  let startChirho = mkRealSrcLoc (fsLit "case") lineChirho 1
  parsedChirho <- case unP parseType (initParserState (initParserOpts sessionChirho) (stringToStringBuffer stringChirho) startChirho) of
    POk _ parsedChirho -> pure parsedChirho
    PFailed _ -> error ("line " ++ show lineChirho ++ " does not parse: " ++ stringChirho)
  -- The next_s names are found by their spelling.
  (renamedChirho, _) <- bindLocalNames (map fst (reverse scopeChirho)) (rnLHsType GHCiCtx parsedChirho)
  tcExtendNameTyVarEnv (reverse scopeChirho) (solveEqualities "case" (checkChirho renamedChirho))

-- * Printing types

showTypeChirho :: Type -> TcM String
showTypeChirho tyChirho = do
  zonkedChirho <- liftZonkM (zonkTcType tyChirho)
  pure (typeTextChirho 0 zonkedChirho)

-- | How tightly the context binds: 0 not at all, 1 the left of an arrow, 2 an argument.
typeTextChirho :: Int -> Type -> String
typeTextChirho levelChirho sortChirho = case expandTypeSynonyms sortChirho of
  _ | isLiftedTypeKind sortChirho -> "Type"
    | isConstraintKind sortChirho -> "Constraint"
  TyVarTy varChirho
    | isMetaTyVar varChirho -> "?" ++ typeTextChirho 2 (tyVarKind varChirho)
    | otherwise -> getOccString varChirho
  LitTy litChirho -> case litChirho of
    NumTyLit numberChirho -> show numberChirho
    StrTyLit stringChirho -> show (unpackFS stringChirho)
    CharTyLit charChirho -> show charChirho
  tyChirho@(ForAllTy _ _) ->
    let (varsChirho, bodyChirho) = splitForAllTyCoVars tyChirho
    in parenChirho 0 ("forall " ++ unwords (map getOccString varsChirho) ++ ". " ++ typeTextChirho 0 bodyChirho)
  FunTy flagChirho multChirho argumentChirho resultChirho ->
    let arrowChirho
          | isInvisibleFunArg flagChirho = " => "
          | isManyTy multChirho = " -> "
          | otherwise = " %" ++ typeTextChirho 2 multChirho ++ " -> "
    in parenChirho 0 (typeTextChirho 1 argumentChirho ++ arrowChirho ++ typeTextChirho 0 resultChirho)
  CastTy innerChirho _ -> typeTextChirho levelChirho innerChirho
  CoercionTy _ -> "co"
  tyChirho | (calleeChirho, argumentsChirho@(_ : _)) <- splitAppTys tyChirho
     , Nothing <- splitTyConApp_maybe tyChirho ->
         parenChirho 1 (unwords (typeTextChirho 2 calleeChirho : map (typeTextChirho 2) argumentsChirho))
  tyChirho -> case splitTyConApp_maybe tyChirho of
    Nothing -> error "a type of no known form"
    Just (conChirho, allChirho)
      | nameChirho == "List", [elementChirho] <- argumentsChirho -> "[" ++ typeTextChirho 0 elementChirho ++ "]"
      | isTupleTyCon conChirho, length argumentsChirho == tyConArity conChirho ->
          "(" ++ intercalate ", " (map (typeTextChirho 0) argumentsChirho) ++ ")"
      | null argumentsChirho -> nameChirho
      | otherwise -> parenChirho 1 (unwords (nameChirho : map (typeTextChirho 2) argumentsChirho))
      where
        argumentsChirho = filterOutInvisibleTypes conChirho allChirho
        nameChirho = getOccString conChirho
  where parenChirho limitChirho stringChirho = if levelChirho > limitChirho then "(" ++ stringChirho ++ ")" else stringChirho

-- * Printing evidence

allBindsChirho :: OutChirho -> TcM (VarEnv EvTerm)
allBindsChirho outChirho = do
  knownChirho <- readTcRef (evidenceChirho outChirho)
  mkVarEnv <$> concat <$> mapM bindsOfChirho knownChirho

bindsOfChirho :: TcEvBinds -> TcM [(EvVar, EvTerm)]
bindsOfChirho bindsChirho = do
  allChirho <- case bindsChirho of
    EvBinds bagChirho -> pure (bagToList bagChirho)
    TcEvBinds varChirho@EvBindsVar {} -> bagToList . evBindMapBinds <$> getTcEvBindsMap varChirho
    TcEvBinds CoEvBindsVar {} -> pure []
  pure [ (eb_lhs bindChirho, eb_rhs bindChirho) | bindChirho <- allChirho ]

-- | A term with every bound variable replaced by what it stands for, and without types and
-- coercions.
showEvidenceChirho :: VarEnv EvTerm -> EvTerm -> TcM String
showEvidenceChirho bindsChirho = goChirho bindsChirho emptyVarSet
  where
    goChirho envChirho seenChirho = \case
      EvExpr coreChirho -> exprChirho envChirho seenChirho coreChirho
      EvTypeable tyChirho _ -> (\stringChirho -> "typeable " ++ stringChirho) <$> showTypeChirho tyChirho
      EvFun { et_given = givensChirho, et_binds = innerChirho, et_body = bodyChirho } -> do
        moreChirho <- bindsOfChirho innerChirho
        stringChirho <- goChirho (extendVarEnvList envChirho moreChirho) seenChirho (EvExpr (Var bodyChirho))
        namesChirho <- mapM givenChirho givensChirho
        pure ("\\" ++ unwords namesChirho ++ " -> " ++ stringChirho)
    exprChirho envChirho seenChirho coreChirho = case collectArgsChirho coreChirho of
      (Var varChirho, argumentsChirho)
        | Just termChirho <- lookupVarEnv envChirho varChirho ->
            if varChirho `elemVarSet` seenChirho
              then pure "again"
              else do
                stringChirho <- goChirho envChirho (extendVarSet seenChirho varChirho) termChirho
                appliedChirho envChirho seenChirho stringChirho argumentsChirho
        | DFunId {} <- idDetails varChirho -> do
            headChirho <- instanceChirho (idType varChirho)
            appliedChirho envChirho seenChirho headChirho argumentsChirho
        | getOccString varChirho == "$WSrcLoc" -> pure "place"
        | otherwise -> do
            nameChirho <- if isExternalName (getName varChirho) then pure (getOccString varChirho) else givenChirho varChirho
            appliedChirho envChirho seenChirho nameChirho argumentsChirho
      (Lit constantChirho, []) -> pure (literalChirho constantChirho)
      (Lam varChirho bodyChirho, []) -> do
        stringChirho <- exprChirho envChirho seenChirho bodyChirho
        sortChirho <- givenChirho varChirho
        pure ("\\" ++ sortChirho ++ " -> " ++ stringChirho)
      (Coercion _, []) -> pure "co"
      -- What cannot be satisfied is taken apart, for what follows from it.
      (Case innerChirho _ _ _, []) | (Var varChirho, [_]) <- collectArgsChirho innerChirho, getOccString varChirho == "unsatisfiable" ->
        exprChirho envChirho seenChirho innerChirho
      -- Only the term of an error that was put off is anything else.
      (_, []) -> pure "deferred"
      (calleeChirho, argumentsChirho) -> do
        stringChirho <- exprChirho envChirho seenChirho calleeChirho
        appliedChirho envChirho seenChirho stringChirho argumentsChirho
    appliedChirho envChirho seenChirho stringChirho argumentsChirho = do
      textsChirho <- mapM (exprChirho envChirho seenChirho) argumentsChirho
      pure (if null textsChirho then stringChirho else stringChirho ++ "(" ++ intercalate ", " textsChirho ++ ")")
    givenChirho varChirho = (\tyChirho -> "<" ++ tyChirho ++ ">") <$> showTypeChirho (idType varChirho)
    instanceChirho tyChirho =
      let (_, _, clsChirho, typesChirho) = tcSplitDFunTy tyChirho
      in (\stringChirho -> "{" ++ stringChirho ++ "}") <$> showTypeChirho (mkTyConApp (classTyCon clsChirho) typesChirho)

-- | The head and the arguments that are neither types nor casts of either.
collectArgsChirho :: CoreExpr -> (CoreExpr, [CoreExpr])
collectArgsChirho = goChirho []
  where
    goChirho argumentsChirho = \case
      App calleeChirho (Type _) -> goChirho argumentsChirho calleeChirho
      App calleeChirho argumentChirho -> goChirho (argumentChirho : argumentsChirho) calleeChirho
      Cast innerChirho _ -> goChirho argumentsChirho innerChirho
      Lam varChirho bodyChirho | isTyVar varChirho -> goChirho argumentsChirho bodyChirho
      otherChirho -> (otherChirho, argumentsChirho)

literalChirho :: Literal -> String
literalChirho = \case
  LitNumber _ numberChirho -> show numberChirho
  LitChar charChirho -> show charChirho
  LitString stringChirho -> show stringChirho
  otherChirho -> renderWithContext defaultSDocContext (ppr otherChirho)
