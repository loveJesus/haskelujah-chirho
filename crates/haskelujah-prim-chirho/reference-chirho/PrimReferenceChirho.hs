-- For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

-- Read only the installed compiler's own primitive interfaces. Alpha-normalize
-- variable names by binder index. See the primitive interfaces workflow.
module Main (main) where

import Data.List (elemIndex, intercalate, sort)
import GHC.Builtin.PrimOps
import GHC.Builtin.Types.Prim (exposedPrimTyCons)
import GHC.Builtin.Utils (ghcPrimExports, ghcPrimFixities)
import GHC.Core.TyCo.Rep (Type(..))
import GHC.Core.TyCon
import GHC.Core.Type (expandTypeSynonyms, filterOutInvisibleTypes, isManyTy)
import GHC.Types.Fixity (Fixity(..), FixityDirection(..))
import GHC.Types.Id.Make (ghcPrimIds)
import GHC.Types.Avail (availNames)
import GHC.Types.Name (Name, NamedThing(getOccName), OccName, isTyConName, isVarName, nameModule, occNameString)
import GHC.Types.Var
import GHC.Unit.Module (moduleName, moduleNameString, moduleUnit, unitString)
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

renderChirho :: [Var] -> Type -> String
renderChirho scopeChirho tyChirho = case tyChirho of
  TyVarTy variableChirho ->
    case elemIndex variableChirho scopeChirho of
      Just indexChirho -> "v" ++ show indexChirho
      Nothing -> error "unbound primitive variable"
  ForAllTy (Bndr variableChirho flagChirho) bodyChirho ->
    visibilityChirho flagChirho ++ ":" ++ kindChirho scopeChirho variableChirho ++ ";" ++
    renderChirho (scopeChirho ++ [variableChirho]) bodyChirho
  FunTy flagChirho multChirho domainChirho rangeChirho ->
    let arrowChirho | not (isVisibleFunArg flagChirho) = "=>"
                    | isManyTy multChirho = "->"
                    | otherwise = "%" ++ renderChirho scopeChirho multChirho
    in applicationChirho scopeChirho arrowChirho [domainChirho, rangeChirho]
  TyConApp conChirho argsChirho ->
    let nameChirho | isUnboxedTupleTyCon conChirho = "tuple"
                   | otherwise = occNameString (getOccName conChirho)
    in applicationChirho scopeChirho nameChirho (filterOutInvisibleTypes conChirho argsChirho)
  _ -> error "unsupported form in primitive interface"

applicationChirho :: [Var] -> String -> [Type] -> String
applicationChirho scopeChirho headChirho argumentsChirho =
  headChirho ++ "(" ++ intercalate "," (map (renderChirho scopeChirho) argumentsChirho) ++ ")"

kindChirho :: [Var] -> Var -> String
kindChirho scopeChirho = renderChirho scopeChirho . expandTypeSynonyms . varType

typeRowChirho :: TyCon -> String
typeRowChirho conChirho =
  let bindersChirho = tyConBinders conChirho
      scopeChirho = map binderVar bindersChirho
      parameterChirho binderChirho roleValueChirho =
        visibilityChirho (tyConBinderForAllTyFlag binderChirho)
        ++ roleChirho roleValueChirho ++ ":"
        ++ kindChirho scopeChirho (binderVar binderChirho) ++ ";"
      parametersChirho = zipWith parameterChirho bindersChirho (tyConRoles conChirho)
  in intercalate "\t"
       ["type", occNameString (getOccName conChirho),
        concat parametersChirho ++ renderChirho scopeChirho (expandTypeSynonyms (tyConResKind conChirho))]

wiredRowChirho :: Var -> String
wiredRowChirho idChirho =
  let nameChirho = getOccName idChirho
  in intercalate "\t" ["wired", occNameString nameChirho, fixityChirho nameChirho,
       renderChirho [] (varType idChirho)]

opRowChirho :: PrimOp -> String
opRowChirho opChirho =
  let nameChirho = primOpOcc opChirho
  in intercalate "\t"
       ["op", show (primOpTag opChirho), occNameString nameChirho,
        if isComparisonPrimOp opChirho then "compare" else "general",
        effectChirho (primOpEffect opChirho), show (primOpOutOfLine opChirho),
        fixityChirho nameChirho, renderChirho [] (primOpType opChirho)]

exportChirho :: Name -> String
exportChirho nameChirho =
  let ownerChirho = nameModule nameChirho
      namespaceChirho | isTyConName nameChirho = "type"
                      | isVarName nameChirho = "value"
                      | otherwise = error "unaccounted primitive namespace"
  in intercalate "\t" [unitString (moduleUnit ownerChirho),
                       moduleNameString (moduleName ownerChirho),
                       namespaceChirho, occNameString (getOccName nameChirho)]

main :: IO ()
main = do
  argsChirho <- getArgs
  case argsChirho of
    [] -> do
      mapM_ putStrLn (map opRowChirho allThePrimOps)
      mapM_ putStrLn (sort (map typeRowChirho exposedPrimTyCons))
      mapM_ putStrLn (sort (map wiredRowChirho ghcPrimIds))
    ["--exports-chirho"] ->
      mapM_ putStrLn (sort (map exportChirho (concatMap availNames ghcPrimExports)))
    _ -> fail "expected --exports-chirho or no arguments"
