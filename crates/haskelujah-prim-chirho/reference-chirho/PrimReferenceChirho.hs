-- For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

-- Read only the installed compiler's own primitive interfaces. Alpha-normalize
-- variable names by binder index. See the primitive interfaces workflow.
module Main (main) where

import Control.Monad (forM, unless)
import Control.Monad.IO.Class (liftIO)
import Data.List (elemIndex, intercalate, sort)
import GHC (TyThing(AnId), getSession, getSessionDynFlags, lookupName, runGhc, setSessionDynFlags)
import GHC.Driver.DynFlags (DynFlags(packageDBFlags), PackageDBFlag(NoUserPackageDB))
import GHC.Driver.Env (hsc_units)
import GHC.Driver.Main (hscGetModuleInterface)
import GHC.Unit.Info (mkUnit, unitPackageNameString)
import GHC.Unit.Module.ModIface (mi_exports, mi_module)
import GHC.Unit.State (listUnitInfo)
import GHC.Builtin.PrimOps
import GHC.Builtin.Types.Prim (exposedPrimTyCons)
import GHC.Builtin.Utils (ghcPrimExports, ghcPrimFixities)
import GHC.Core.TyCo.Rep (Type(..))
import GHC.Core.TyCon
import GHC.Core.Type (expandTypeSynonyms, filterOutInvisibleTypes, getRuntimeRep, isManyTy)
import GHC.Types.Fixity (Fixity(..), FixityDirection(..))
import GHC.Types.Id.Make (ghcPrimIds)
import GHC.Types.Avail (availNames)
import GHC.Types.Name (Name, NamedThing(getOccName), OccName, isTyConName, isVarName, nameModule, occNameString)
import GHC.Types.Var
import GHC.Unit.Module (mkModule, mkModuleName, moduleName, moduleNameString, moduleUnit, unitString)
import System.Environment (getArgs)

visibilityChirho :: ForAllTyFlag -> String
visibilityChirho Inferred = "I"
visibilityChirho Specified = "S"
visibilityChirho Required = "R"

roleChirho :: Role -> String
roleChirho Nominal = "N"
roleChirho Representational = "R"
roleChirho Phantom = "P"

effectChirho :: PrimOpEffect -> String
effectChirho NoEffect = "NoEffect"
effectChirho CanFail = "CanFail"
effectChirho ThrowsException = "ThrowsException"
effectChirho ReadWriteEffect = "ReadWriteEffect"

fixityChirho :: OccName -> String
fixityChirho nameChirho =
  case lookup nameChirho ghcPrimFixities of
    Nothing -> "-"
    Just (Fixity levelChirho directionChirho) ->
      show levelChirho ++ case directionChirho of
        InfixL -> "L"
        InfixR -> "R"
        InfixN -> "N"

-- Source syntax omits inferred type arguments. The checked arena has to
-- preserve these, including tuple component representations and levities.
data ViewChirho = SurfaceChirho | ArenaChirho

renderChirho :: ViewChirho -> [Var] -> Type -> String
renderChirho viewChirho scopeChirho tyChirho = case tyChirho of
  TyVarTy variableChirho ->
    case elemIndex variableChirho scopeChirho of
      Just indexChirho -> "v" ++ show indexChirho
      Nothing -> error "unbound primitive variable"
  ForAllTy (Bndr variableChirho flagChirho) bodyChirho ->
    visibilityChirho flagChirho ++ ":" ++ kindChirho viewChirho scopeChirho variableChirho ++ ";" ++
    renderChirho viewChirho (scopeChirho ++ [variableChirho]) bodyChirho
  FunTy flagChirho multChirho domainChirho rangeChirho ->
    let arrowChirho | not (isVisibleFunArg flagChirho) = "=>"
                    | isManyTy multChirho = "->"
                    | otherwise = "%" ++ renderChirho viewChirho scopeChirho multChirho
    in case viewChirho of
        ArenaChirho | isVisibleFunArg flagChirho && not (isManyTy multChirho) ->
          applicationChirho viewChirho scopeChirho "FUN"
            [multChirho, expandTypeSynonyms (getRuntimeRep domainChirho),
             expandTypeSynonyms (getRuntimeRep rangeChirho), domainChirho, rangeChirho]
        _ -> applicationChirho viewChirho scopeChirho arrowChirho [domainChirho, rangeChirho]
  TyConApp conChirho argsChirho ->
    let nameChirho | isUnboxedTupleTyCon conChirho = "tuple"
                   | otherwise = occNameString (getOccName conChirho)
        shownChirho = case viewChirho of
          SurfaceChirho -> filterOutInvisibleTypes conChirho argsChirho
          ArenaChirho -> map expandTypeSynonyms argsChirho
    in applicationChirho viewChirho scopeChirho nameChirho shownChirho
  _ -> error "unsupported form in primitive interface"

applicationChirho :: ViewChirho -> [Var] -> String -> [Type] -> String
applicationChirho viewChirho scopeChirho headChirho argumentsChirho =
  headChirho ++ "(" ++ intercalate "," (map (renderChirho viewChirho scopeChirho) argumentsChirho) ++ ")"

kindChirho :: ViewChirho -> [Var] -> Var -> String
kindChirho viewChirho scopeChirho = renderChirho viewChirho scopeChirho . expandTypeSynonyms . varType

typeRowChirho :: ViewChirho -> TyCon -> String
typeRowChirho viewChirho conChirho =
  let bindersChirho = tyConBinders conChirho
      scopeChirho = map binderVar bindersChirho
      parameterChirho binderChirho roleValueChirho =
        visibilityChirho (tyConBinderForAllTyFlag binderChirho)
        ++ roleChirho roleValueChirho ++ ":"
        ++ kindChirho viewChirho scopeChirho (binderVar binderChirho) ++ ";"
      parametersChirho = zipWith parameterChirho bindersChirho (tyConRoles conChirho)
  in intercalate "\t"
       ["type", occNameString (getOccName conChirho),
        concat parametersChirho ++ renderChirho viewChirho scopeChirho (expandTypeSynonyms (tyConResKind conChirho))]

wiredRowChirho :: Var -> String
wiredRowChirho idChirho =
  let nameChirho = getOccName idChirho
  in intercalate "\t" ["wired", occNameString nameChirho, fixityChirho nameChirho,
       renderChirho SurfaceChirho [] (varType idChirho)]

opRowChirho :: PrimOp -> String
opRowChirho opChirho =
  let nameChirho = primOpOcc opChirho
  in intercalate "\t"
       ["op", show (primOpTag opChirho), occNameString nameChirho,
        if isComparisonPrimOp opChirho then "compare" else "general",
        effectChirho (primOpEffect opChirho), show (primOpOutOfLine opChirho),
        fixityChirho nameChirho, renderChirho SurfaceChirho [] (primOpType opChirho)]

arenaRowsChirho :: [String]
arenaRowsChirho =
  let rowChirho nsChirho nameChirho tyChirho =
        intercalate "\t" [nsChirho, occNameString nameChirho, renderChirho ArenaChirho [] tyChirho]
      opsChirho = [rowChirho "op" (primOpOcc opChirho) (primOpType opChirho) | opChirho <- allThePrimOps]
      wiredChirho = [rowChirho "wired" (getOccName varChirho) (varType varChirho) | varChirho <- ghcPrimIds]
  in sort (opsChirho ++ wiredChirho ++ map (typeRowChirho ArenaChirho) exposedPrimTyCons)

exportChirho :: Name -> String
exportChirho nameChirho =
  let ownerChirho = nameModule nameChirho
      namespaceChirho | isTyConName nameChirho = "type"
                      | isVarName nameChirho = "value"
                      | otherwise = error "unaccounted primitive namespace"
  in intercalate "\t" [unitString (moduleUnit ownerChirho),
                       moduleNameString (moduleName ownerChirho),
                       namespaceChirho, occNameString (getOccName nameChirho)]

-- The Haskell wrappers have their own checked types. In particular, a
-- variable written a_levpoly is not a promise of a levity-polymorphic binder.
wrapperRowsChirho :: FilePath -> IO [String]
wrapperRowsChirho libdirChirho = runGhc (Just libdirChirho) $ do
  flagsChirho <- getSessionDynFlags
  setSessionDynFlags flagsChirho { packageDBFlags = [NoUserPackageDB] }
  envChirho <- getSession
  infoChirho <- case filter ((== "ghc-internal") . unitPackageNameString)
                          (listUnitInfo (hsc_units envChirho)) of
    [pkgChirho] -> pure pkgChirho
    _ -> fail "expected one ghc-internal"
  let ownerChirho = mkModule (mkUnit infoChirho) (mkModuleName "GHC.Internal.PrimopWrappers")
  interfaceChirho <- liftIO (hscGetModuleInterface envChirho ownerChirho)
  unless (mi_module interfaceChirho == ownerChirho) $ fail "wrong wrapper module"
  rowsChirho <- forM (concatMap availNames (mi_exports interfaceChirho)) $ \nameChirho -> do
    unless (nameModule nameChirho == ownerChirho) $ fail "foreign wrapper export"
    thingChirho <- lookupName nameChirho
    case thingChirho of
      Just (AnId valueChirho) | varName valueChirho == nameChirho ->
        pure $ exportChirho nameChirho ++ "\t" ++ renderChirho ArenaChirho [] (varType valueChirho)
      _ -> fail "wrapper without a defining value"
  pure (sort rowsChirho)

main :: IO ()
main = do
  argsChirho <- getArgs
  case argsChirho of
    [] -> do
      mapM_ putStrLn (map opRowChirho allThePrimOps)
      mapM_ putStrLn (sort (map (typeRowChirho SurfaceChirho) exposedPrimTyCons))
      mapM_ putStrLn (sort (map wiredRowChirho ghcPrimIds))
    ["--exports-chirho"] ->
      mapM_ putStrLn (sort (map exportChirho (concatMap availNames ghcPrimExports)))
    ["--arena-chirho"] -> mapM_ putStrLn arenaRowsChirho
    ["--wrappers-chirho", libdirChirho] -> wrapperRowsChirho libdirChirho >>= mapM_ putStrLn
    _ -> fail "expected --wrappers-chirho LIBDIR, --arena-chirho, --exports-chirho or no arguments"
