-- For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

-- | Which modules the file holds, their interfaces as GHC wrote them, and the
-- declarations GHC leaves out of its interfaces because it has them built in.
-- workflow: next-pipeline-chirho/sources-chirho/library-interfaces-chirho
module ModulesChirho
  ( LoadedChirho(..)
  , PackageChirho(..)
  , loadModulesChirho
  , moduleKeyChirho
  , packagesChirho
  , wiredInSeedChirho
  , wiredInThingChirho
  ) where

import Data.List (sortOn)
import Data.Maybe (isNothing)
import Data.Version (showVersion)
import System.FilePath ((<.>), (</>))

import GHC.Builtin.Names (gHC_PRIM)
import GHC.Builtin.PrimOps.Ids (allThePrimOpIds)
import GHC.Builtin.Types (wiredInTyCons)
import GHC.Builtin.Types.Literals (typeNatTyCons)
import GHC.Builtin.Types.Prim (primTyCons)
import GHC.Builtin.Utils (wiredInIds)
import qualified GHC.Data.ShortText as ST
import GHC.Data.Maybe (MaybeErr(..))
import GHC.Driver.Env
import GHC.Iface.Load (getGhcPrimIface, readIface)
import GHC.Types.Name (Name, wiredInNameTyThing_maybe)
import GHC.Types.TyThing
import GHC.Unit.Info
import GHC.Unit.Module (Module, ModuleName, mkModule, moduleName, moduleNameSlashes, moduleNameString, moduleUnit)
import GHC.Unit.Module.ModIface (ModIface)
import GHC.Unit.State

data PackageChirho = PackageChirho
  { packageNameChirho :: String
  , packageVersionChirho :: String
  , packageInfoChirho :: UnitInfo
  -- | Modules the package exposes that belong to another one.
  , packageReexportsChirho :: [(ModuleName, Module)]
  }

data LoadedChirho = LoadedChirho
  { loadedModuleChirho :: Module
  , loadedExposedChirho :: Bool
  , loadedIfaceChirho :: ModIface
  }

-- | GHC itself, its build tools and Cabal: programs use them, the library does not.
excludedChirho :: [String]
excludedChirho =
  [ "Cabal", "Cabal-syntax", "ghc", "ghc-boot", "ghc-toolchain", "ghci", "haddock-api"
  , "haddock-library" ]

packagesChirho :: HscEnv -> [PackageChirho]
packagesChirho envChirho = sortOn packageNameChirho
  [ PackageChirho
      { packageNameChirho = nameChirho
      , packageVersionChirho = showVersion (unitPackageVersion infoChirho)
      , packageInfoChirho = infoChirho
      , packageReexportsChirho = sortOn (moduleNameString . fst)
          [ (visibleChirho, originChirho)
          | (visibleChirho, Just originChirho) <- unitExposedModules infoChirho ]
      }
  | infoChirho <- listUnitInfo (hsc_units envChirho)
  , let nameChirho = unitPackageNameString infoChirho
  , nameChirho `notElem` excludedChirho
  ]

-- | A module by its package's name and its own, the same in every GHC installation.
moduleKeyChirho :: HscEnv -> Module -> (String, String)
moduleKeyChirho envChirho moduleChirho =
  ( maybe (error ("no package for " ++ textChirho)) unitPackageNameString
      (lookupUnit (hsc_units envChirho) (moduleUnit moduleChirho))
  , textChirho )
  where textChirho = moduleNameString (moduleName moduleChirho)

-- | Every module of a package, exposed and hidden, from the interface installed with it.
loadModulesChirho :: HscEnv -> PackageChirho -> IO [LoadedChirho]
loadModulesChirho envChirho packageChirho = mapM loadChirho modulesChirho
  where
    infoChirho = packageInfoChirho packageChirho
    modulesChirho = sortOn (moduleNameString . fst) $
      [ (nameChirho, True)
      | (nameChirho, originChirho) <- unitExposedModules infoChirho, isNothing originChirho ]
      ++ [ (nameChirho, False) | nameChirho <- unitHiddenModules infoChirho ]
    loadChirho (nameChirho, exposedChirho) =
      LoadedChirho moduleChirho exposedChirho <$> ifaceChirho
      where
        moduleChirho = mkModule (mkUnit infoChirho) nameChirho
        ifaceChirho
          | moduleChirho == gHC_PRIM = pure (getGhcPrimIface (hsc_hooks envChirho))
          | otherwise = tryChirho (map ST.unpack (unitImportDirs infoChirho))
        tryChirho [] = fail ("no interface for " ++ moduleNameString nameChirho)
        tryChirho (directoryChirho : restChirho) = do
          resultChirho <- readIface (hsc_hooks envChirho) (hsc_logger envChirho)
            (hsc_dflags envChirho) (hsc_NC envChirho) moduleChirho
            (directoryChirho </> moduleNameSlashes nameChirho <.> "hi")
          case resultChirho of
            Succeeded loadedChirho -> pure loadedChirho
            Failed _ -> tryChirho restChirho

-- | The things GHC has built in whether or not an interface mentions them.
wiredInSeedChirho :: [TyThing]
wiredInSeedChirho =
  map ATyCon (primTyCons ++ wiredInTyCons ++ typeNatTyCons)
    ++ map AnId (wiredInIds ++ allThePrimOpIds)

-- | The declaration a built-in name belongs to: a constructor's type, a method's class.
wiredInThingChirho :: Name -> Maybe TyThing
wiredInThingChirho nameChirho = topChirho <$> wiredInNameTyThing_maybe nameChirho
  where topChirho thingChirho = maybe thingChirho topChirho (tyThingParent_maybe thingChirho)
