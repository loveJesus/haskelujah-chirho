-- For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

-- Reference only. GHC.Driver.Main loads package interfaces in the same way as
-- GHC's getModuleInfo, including the wired GHC.Internal.Prim exports.
-- workflow: next-pipeline-chirho/reference-chirho/exports-chirho
module Main (main) where

import Control.Monad (forM_, unless)
import Control.Monad.IO.Class (liftIO)
import Data.List (intercalate, sort, sortOn)
import Data.Maybe (fromMaybe)
import GHC (getSession, getSessionDynFlags, runGhc, setSessionDynFlags)
import GHC.Data.FastString (unpackFS)
import GHC.Driver.Env (HscEnv, hsc_units)
import GHC.Driver.DynFlags (DynFlags(packageDBFlags), PackageDBFlag(NoUserPackageDB))
import GHC.Driver.Main (hscGetModuleInterface)
import GHC.Types.Avail (AvailInfo(..))
import GHC.Types.Name (Name, nameModule, nameOccName)
import GHC.Types.Name.Occurrence
  (fieldOcc_maybe, isDataOcc, isTcOcc, isVarOcc, occNameString)
import GHC.Unit.Info
  (UnitInfo, mkUnit, unitExposedModules, unitHiddenModules, unitPackageIdString, unitPackageNameString)
import GHC.Unit.Module (Module, mkModule, moduleName, moduleNameString, moduleUnit, unitString)
import GHC.Unit.Module.ModIface (mi_exports, mi_module)
import GHC.Unit.State (listUnitInfo)
import System.Environment (getArgs)
import System.IO (hSetEncoding, stdout, utf8)

moduleFieldsChirho :: Module -> [String]
moduleFieldsChirho modChirho =
  [unitString (moduleUnit modChirho), moduleNameString (moduleName modChirho)]

-- The field namespace carries its first constructor. Its discriminator is
-- distinct from the AvailTC parent, which identifies a type or class.
nameFieldsChirho :: Name -> [String]
nameFieldsChirho nameChirho =
  moduleFieldsChirho (nameModule nameChirho) ++
    [nsChirho, occNameString occChirho]
  where
    occChirho = nameOccName nameChirho
    nsChirho
      | Just conChirho <- fieldOcc_maybe occChirho = "field:" ++ unpackFS conChirho
      | isTcOcc occChirho = "type"
      | isDataOcc occChirho = "data"
      | isVarOcc occChirho = "value"
      | otherwise = error "unknown exported namespace"

recordChirho :: [String] -> String
recordChirho fieldsChirho
  | any invalidChirho fieldsChirho = error "invalid field in export record"
  | otherwise = intercalate "\t" fieldsChirho
  where
    invalidChirho sChirho = null sChirho || any (\cChirho -> elem cChirho "\t\r\n") sChirho

-- An AvailTC can export a child without exporting the parent. Only the
-- listed names are in scope. Preserve every membership edge.
exportsChirho :: AvailInfo -> [String]
exportsChirho (Avail nameChirho) = [recordChirho ("E" : nameFieldsChirho nameChirho)]
exportsChirho (AvailTC parentChirho namesChirho) =
  [ recordChirho ("E" : nameFieldsChirho nameChirho ++ ownerChirho nameChirho)
  | nameChirho <- namesChirho ]
  where
    ownerChirho nameChirho
      | parentChirho == nameChirho = []
      | otherwise = nameFieldsChirho parentChirho

packageChirho :: HscEnv -> UnitInfo -> IO ()
packageChirho envChirho infoChirho = do
  let unitChirho = mkUnit infoChirho
      exposedChirho = [(nChirho, "exposed", destChirho)
                      | (nChirho, destChirho) <- unitExposedModules infoChirho]
      hiddenChirho = [(nChirho, "hidden", Nothing) | nChirho <- unitHiddenModules infoChirho]
      orderChirho (nChirho, _, _) = moduleNameString nChirho
  putStrLn $ recordChirho
    ["P", unitPackageNameString infoChirho, unitPackageIdString infoChirho, unitString unitChirho,
     show (length exposedChirho + length hiddenChirho)]
  forM_ (sortOn orderChirho (exposedChirho ++ hiddenChirho)) $
    \(nChirho, visibilityChirho, destChirho) -> do
      let providerChirho = fromMaybe (mkModule unitChirho nChirho) destChirho
      interfaceChirho <- hscGetModuleInterface envChirho providerChirho
      unless (mi_module interfaceChirho == providerChirho) $
        fail ("wrong interface for " ++ moduleNameString nChirho)
      let rowsChirho = sort (concatMap exportsChirho (mi_exports interfaceChirho))
      putStrLn $ recordChirho $
        ["M", unitPackageNameString infoChirho, moduleNameString nChirho, visibilityChirho]
        ++ moduleFieldsChirho providerChirho ++ [show (length rowsChirho)]
      mapM_ putStrLn rowsChirho

main :: IO ()
main = do
  [libdirChirho] <- getArgs
  hSetEncoding stdout utf8
  runGhc (Just libdirChirho) $ do
    flagsChirho <- getSessionDynFlags
    setSessionDynFlags flagsChirho { packageDBFlags = [NoUserPackageDB] }
    envChirho <- getSession
    let installedChirho = listUnitInfo (hsc_units envChirho)
    liftIO $ forM_ ["ghc-internal", "ghc-prim", "base"] $ \pkgChirho ->
      case filter (\iChirho -> unitPackageNameString iChirho == pkgChirho) installedChirho of
        [infoChirho] -> packageChirho envChirho infoChirho
        _ -> fail ("expected one installed package for " ++ pkgChirho)
