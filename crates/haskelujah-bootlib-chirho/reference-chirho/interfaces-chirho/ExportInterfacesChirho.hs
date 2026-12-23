-- For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

{-# LANGUAGE BangPatterns #-}

-- | Writes the typed interfaces of the libraries installed with this GHC as one file, and
-- beside it how many of each thing GHC has in them. The reader is
-- `src/interfaces_chirho`; `pack_interfaces_chirho.py` runs this and compresses the file.
-- workflow: next-pipeline-chirho/sources-chirho/library-interfaces-chirho
module Main (main) where

import Control.Monad (unless)
import Control.Monad.IO.Class (liftIO)
import qualified Data.ByteString as BS
import qualified Data.ByteString.Builder as B
import qualified Data.ByteString.Lazy as BL
import Data.List (sortBy, sortOn)
import qualified Data.Map.Strict as M
import Data.Maybe (mapMaybe)
import Data.Ord (Down(..), comparing)
import qualified Data.Set as S
import System.Environment (getArgs)

import GHC (getSessionDynFlags, runGhc, setSessionDynFlags)
import GHC.Core.TyCon (isTyConAssoc)
import GHC.CoreToIface (toIfaceType)
import GHC.Data.FastString (FastString, LexicalFastString(..), bytesFS, fsLit, unpackFS)
import GHC.Driver.Env (HscEnv, hsc_dflags)
import GHC.Driver.Monad (getSession)
import GHC.Driver.Session (platformMisc)
import GHC.Settings (platformMisc_targetPlatformString)
import GHC.Iface.Decl (tyThingToIfaceDecl)
import GHC.Iface.Syntax
import GHC.Types.Id (idType)
import GHC.Types.Name
import GHC.Types.SafeHaskell (SafeHaskellMode(..), getSafeMode)
import GHC.Types.TyThing (TyThing(..))
import GHC.Unit.Module (moduleName)
import GHC.Unit.Module.Deps (dep_finsts, dep_orphs)
import GHC.Unit.Module.ModIface
import GHC.Version (cProjectVersion)

import CountsChirho
import EncodeSyntaxChirho ()
import ModulesChirho
import StreamChirho

-- | A module's interface with the declarations written for it and the built-in ones that
-- belong to it.
data EntryChirho = EntryChirho LoadedChirho [IfaceDecl] [IfaceDecl]

type ModuleKeyChirho = (String, String)

-- | A name as every installation of this GHC has it: module, name space, the field's
-- parent, spelling.
type NameKeyChirho = (ModuleKeyChirho, Integer, Maybe LexicalFastString, LexicalFastString)

nameKeyChirho :: HscEnv -> Name -> NameKeyChirho
nameKeyChirho envChirho nameChirho =
  ( maybe (error ("a local name in an interface: " ++ getOccString nameChirho))
      (moduleKeyChirho envChirho) (nameModule_maybe nameChirho)
  , spaceChirho, LexicalFastString <$> parentChirho
  , LexicalFastString (occNameFS (nameOccName nameChirho)) )
  where (spaceChirho, parentChirho) = nameSpaceChirho (nameOccName nameChirho)

declsChirho :: LoadedChirho -> [IfaceDecl]
declsChirho = map snd . mi_decls . loadedIfaceChirho

-- | GHC also keeps an interface's workers, floated constants, instance method bodies and
-- type representations, which only unfoldings lead to. An id is written when something in
-- the file leads to it: an export, a declaration, an instance; or when it is a class's
-- default method, whose name GHC derives from the method's.
neededIdChirho :: S.Set Name -> IfaceDecl -> Bool
neededIdChirho mentionedChirho declChirho = case declChirho of
  IfaceId {} -> ifName declChirho `S.member` mentionedChirho
    || isDefaultMethodOcc (nameOccName (ifName declChirho))
  _ -> True

isIdChirho :: IfaceDecl -> Bool
isIdChirho IfaceId {} = True
isIdChirho _ = False

safetyChirho :: SafeHaskellMode -> StreamChirho
safetyChirho modeChirho = case modeChirho of
  Sf_None -> tagChirho 0 []
  Sf_Unsafe -> tagChirho 1 []
  Sf_Trustworthy -> tagChirho 2 []
  Sf_Safe -> tagChirho 3 []
  Sf_SafeInferred -> tagChirho 4 []
  Sf_Ignore -> tagChirho 5 []

-- | What a declaration puts in scope beside itself: a data type's constructors, a class's
-- methods and associated families. A record's selectors have declarations of their own.
bindersChirho :: IfaceDecl -> [Name]
bindersChirho declChirho = ifName declChirho : case declChirho of
  IfaceData { ifCons = consChirho } -> map ifConName (visibleIfConDecls consChirho)
  IfaceClass { ifBody = IfConcreteClass { ifATs = familiesChirho, ifSigs = methodsChirho } } ->
    [ifName familyChirho | IfaceAT familyChirho _ <- familiesChirho]
      ++ [nameChirho | IfaceClassOp nameChirho _ _ <- methodsChirho]
  _ -> []

-- | The coercion a newtype stands for. GHC derives it from the declaration, so it has none
-- of its own; a field that unpacks the newtype mentions it.
newtypeAxiomChirho :: HscEnv -> IfaceDecl -> Maybe NameKeyChirho
newtypeAxiomChirho envChirho declChirho = case declChirho of
  IfaceData { ifCons = IfNewTyCon _ } ->
    let (moduleChirho, _, _, _) = nameKeyChirho envChirho (ifName declChirho)
        axiomChirho = mkNewTyCoOcc (nameOccName (ifName declChirho))
        (spaceChirho, _) = nameSpaceChirho axiomChirho
    in Just (moduleChirho, spaceChirho, Nothing, LexicalFastString (occNameFS axiomChirho))
  _ -> Nothing

-- | A module without its declarations, the fields in the order the reader's
-- `ModIfaceChirho` declares them.
headStreamChirho :: LoadedChirho -> StreamChirho
headStreamChirho loadedChirho = mconcat
  [ encodeChirho (loadedModuleChirho loadedChirho)
  , encodeChirho (loadedExposedChirho loadedChirho)
  , safetyChirho (getSafeMode (mi_trust ifaceChirho))
  , encodeChirho (mi_trust_pkg ifaceChirho)
  , encodeChirho (mi_orphan ifaceChirho)
  , encodeChirho (mi_finsts ifaceChirho)
  , encodeChirho (dep_orphs (mi_deps ifaceChirho))
  , encodeChirho (dep_finsts (mi_deps ifaceChirho))
  , encodeChirho (mi_exports ifaceChirho)
  , encodeChirho (mi_fixities ifaceChirho)
  , encodeChirho (mi_warns ifaceChirho)
  , encodeChirho (mi_defaults ifaceChirho)
  , encodeChirho (mi_insts ifaceChirho)
  , encodeChirho (mi_fam_insts ifaceChirho)
  , encodeChirho (mi_complete_matches ifaceChirho)
  ]
  where ifaceChirho = loadedIfaceChirho loadedChirho

entryDeclsChirho :: EntryChirho -> [IfaceDecl]
entryDeclsChirho (EntryChirho _ writtenChirho wiredInChirho) = writtenChirho ++ wiredInChirho

-- | Everything of an entry, for gathering what it mentions.
entryStreamChirho :: EntryChirho -> StreamChirho
entryStreamChirho entryChirho@(EntryChirho loadedChirho _ _) =
  headStreamChirho loadedChirho <> foldMap encodeChirho (entryDeclsChirho entryChirho)

-- | GHC's built-in declarations, by name: its own lists, then everything built in that an
-- interface or another built-in declaration mentions, until nothing is new.
wiredInDeclsChirho :: [EntryChirho] -> M.Map Name IfaceDecl
wiredInDeclsChirho entriesChirho =
  growChirho M.empty (mapMaybe topLevelChirho wiredInSeedChirho ++ mentionedChirho entriesChirho)
  where
    mentionedChirho = concatMap (thingsChirho . entryStreamChirho)
    thingsChirho streamChirho =
      mapMaybe wiredInThingChirho [nameChirho | NameChirho nameChirho <- tokensChirho streamChirho]
    -- An associated family stands inside its class's declaration.
    topLevelChirho thingChirho = case thingChirho of
      ATyCon conChirho | isTyConAssoc conChirho -> wiredInThingChirho (getName conChirho)
      _ -> Just thingChirho
    growChirho !doneChirho [] = doneChirho
    growChirho !doneChirho thingsLeftChirho =
      growChirho (M.union doneChirho freshChirho)
        (concatMap (thingsChirho . encodeChirho) (M.elems freshChirho))
      where
        freshChirho = M.fromList
          [ (getName thingChirho, builtInDeclChirho thingChirho)
          | thingChirho <- thingsLeftChirho
          , getName thingChirho `M.notMember` doneChirho ]

-- | `tyThingToIfaceDecl`, but for primitive operations and the other built-in ids, whose
-- details the interface language has no word for: those are plain ids here.
builtInDeclChirho :: TyThing -> IfaceDecl
builtInDeclChirho thingChirho = case thingChirho of
  AnId idChirho -> IfaceId
    { ifName = getName idChirho, ifType = toIfaceType (idType idChirho)
    , ifIdDetails = IfVanillaId, ifIdInfo = [] }
  _ -> tyThingToIfaceDecl False thingChirho

data TablesChirho = TablesChirho
  { stringsChirho :: !(M.Map LexicalFastString Int)
  , namesChirho :: !(M.Map Name Int)
  , modulesChirho :: !(M.Map ModuleKeyChirho Int)
  }

gatherChirho :: HscEnv -> TablesChirho -> TokenChirho -> TablesChirho
gatherChirho envChirho tablesChirho tokenChirho = case tokenChirho of
  NumberChirho _ -> tablesChirho
  StringChirho textChirho -> stringChirho textChirho tablesChirho
  NameChirho nameChirho ->
    tablesChirho { namesChirho = M.insertWith (+) nameChirho 1 (namesChirho tablesChirho) }
  ModuleChirho moduleChirho -> moduleUseChirho (moduleKeyChirho envChirho moduleChirho) tablesChirho

stringChirho :: FastString -> TablesChirho -> TablesChirho
stringChirho textChirho tablesChirho = tablesChirho
  { stringsChirho = M.insertWith (+) (LexicalFastString textChirho) 1 (stringsChirho tablesChirho) }

moduleUseChirho :: ModuleKeyChirho -> TablesChirho -> TablesChirho
moduleUseChirho keyChirho tablesChirho =
  tablesChirho { modulesChirho = M.insertWith (+) keyChirho 1 (modulesChirho tablesChirho) }

-- | The most used first, so that common indexes take one byte; ties in the key's order.
rankChirho :: Ord keyChirho => [(keyChirho, Int)] -> [keyChirho]
rankChirho = map fst . sortBy (comparing (\(keyChirho, usesChirho) -> (Down usesChirho, keyChirho)))

indexChirho :: Ord keyChirho => [keyChirho] -> M.Map keyChirho Int
indexChirho = M.fromList . flip zip [0 ..]

main :: IO ()
main = do
  [libdirChirho, outputChirho, countsPathChirho] <- getArgs
  runGhc (Just libdirChirho) $ do
    _ <- getSessionDynFlags >>= setSessionDynFlags
    envChirho <- getSession
    liftIO (exportChirho envChirho outputChirho countsPathChirho)

exportChirho :: HscEnv -> FilePath -> FilePath -> IO ()
exportChirho envChirho outputChirho countsPathChirho = do
  let packageListChirho = packagesChirho envChirho
  loadedChirho <- concat <$> mapM (loadModulesChirho envChirho) packageListChirho
  let keyOfChirho = moduleKeyChirho envChirho
      mentionedChirho = S.fromList
        [ nameChirho
        | oneChirho <- loadedChirho
        , NameChirho nameChirho <- tokensChirho $ entryStreamChirho
            (EntryChirho oneChirho (filter (not . isIdChirho) (declsChirho oneChirho)) []) ]
      writtenDeclsChirho = filter (neededIdChirho mentionedChirho) . declsChirho
      wiredInChirho = M.fromListWith (++)
        [ (fst4Chirho keyChirho, [(keyChirho, declChirho)])
        | (nameChirho, declChirho) <-
            M.toList (wiredInDeclsChirho
              [EntryChirho oneChirho (writtenDeclsChirho oneChirho) [] | oneChirho <- loadedChirho])
        , let keyChirho = nameKeyChirho envChirho nameChirho ]
      entriesChirho =
        [ EntryChirho oneChirho (writtenDeclsChirho oneChirho)
            (map snd (sortOn fst (M.findWithDefault [] ownKeyChirho wiredInChirho)))
        | oneChirho <- loadedChirho
        , let ownKeyChirho = keyOfChirho (loadedModuleChirho oneChirho) ]
      heldChirho = S.fromList (map (keyOfChirho . loadedModuleChirho) loadedChirho)
      homelessChirho = M.keysSet wiredInChirho `S.difference` heldChirho
      streamsChirho = map entryStreamChirho entriesChirho
      mentionsChirho =
        foldl' (\tablesChirho streamChirho ->
                  foldl' (gatherChirho envChirho) tablesChirho (tokensChirho streamChirho))
          (TablesChirho M.empty M.empty M.empty) streamsChirho
      nameListChirho = rankChirho
        [ (nameKeyChirho envChirho nameChirho, usesChirho)
        | (nameChirho, usesChirho) <- M.toList (namesChirho mentionsChirho) ]
      reexportsChirho =
        [ keyOfChirho originChirho
        | packageChirho <- packageListChirho
        , (_, originChirho) <- packageReexportsChirho packageChirho ]
      withModulesChirho = foldr moduleUseChirho mentionsChirho
        (map fst4Chirho nameListChirho ++ reexportsChirho)
      moduleListChirho = rankChirho (M.toList (modulesChirho withModulesChirho))
      platformChirho = platformMisc_targetPlatformString (platformMisc (hsc_dflags envChirho))
      textsChirho =
        [cProjectVersion, platformChirho]
          ++ concat [ [packageNameChirho packageChirho, packageVersionChirho packageChirho]
                     ++ map (snd . keyOfChirho . mkVisibleChirho) (packageReexportsChirho packageChirho)
                   | packageChirho <- packageListChirho ]
          ++ map snd moduleListChirho
      withStringsChirho = foldr stringChirho withModulesChirho
        (map fsLit textsChirho
          ++ concat [ occChirho : [parentTextChirho | Just (LexicalFastString parentTextChirho) <- [parentChirho]]
                    | (_, _, parentChirho, LexicalFastString occChirho) <- nameListChirho ])
      stringListChirho = rankChirho (M.toList (stringsChirho withStringsChirho))
      stringIndexChirho = indexChirho stringListChirho
      moduleIndexChirho = indexChirho moduleListChirho
      packageIndexChirho = indexChirho (map packageNameChirho packageListChirho)
      nameKeyIndexChirho = indexChirho nameListChirho
      nameIndexChirho =
        M.mapWithKey (\nameChirho _ -> nameKeyIndexChirho M.! nameKeyChirho envChirho nameChirho)
          (namesChirho mentionsChirho)
      numberOutChirho = varintChirho . toInteger
      textOutChirho textChirho = numberOutChirho (stringIndexChirho M.! LexicalFastString textChirho)
      stringOutChirho = textOutChirho . fsLit
      moduleOutChirho keyChirho = numberOutChirho (moduleIndexChirho M.! keyChirho)
      listOutChirho itemOutChirho itemsChirho =
        numberOutChirho (length itemsChirho) <> foldMap itemOutChirho itemsChirho
      tokenOutChirho tokenChirho = case tokenChirho of
        NumberChirho valueChirho -> varintChirho valueChirho
        StringChirho textChirho -> textOutChirho textChirho
        NameChirho nameChirho -> numberOutChirho (nameIndexChirho M.! nameChirho)
        ModuleChirho moduleChirho -> moduleOutChirho (keyOfChirho moduleChirho)
      stringBytesChirho = [bytesFS textChirho | LexicalFastString textChirho <- stringListChirho]
      packageRowChirho packageChirho =
        stringOutChirho (packageNameChirho packageChirho)
          <> stringOutChirho (packageVersionChirho packageChirho)
          <> listOutChirho
               (\pairChirho -> stringOutChirho (snd (keyOfChirho (mkVisibleChirho pairChirho)))
                 <> moduleOutChirho (keyOfChirho (snd pairChirho)))
               (packageReexportsChirho packageChirho)
      moduleRowChirho (packageNameOfChirho, moduleNameOfChirho) =
        numberOutChirho (packageIndexChirho M.! packageNameOfChirho) <> stringOutChirho moduleNameOfChirho
      nameRowChirho (moduleKeyOfChirho, spaceChirho, parentChirho, LexicalFastString occChirho) =
        moduleOutChirho moduleKeyOfChirho <> varintChirho spaceChirho
          <> foldMap (\(LexicalFastString parentTextChirho) -> textOutChirho parentTextChirho) parentChirho
          <> textOutChirho occChirho
      bytesChirho = BL.toStrict . B.toLazyByteString
      streamOutChirho = foldMap tokenOutChirho . tokensChirho
      -- The head, an index of the declarations, the declarations.
      bodyChirho (EntryChirho oneChirho writtenChirho wiredInOfChirho) =
        let encodedChirho = map (bytesChirho . streamOutChirho . encodeChirho)
            writtenBytesChirho = encodedChirho writtenChirho
            wiredInBytesChirho = encodedChirho wiredInOfChirho
            rowsChirho declsOfChirho bytesOfChirho =
              listOutChirho
                (\(declChirho, oneBytesChirho) ->
                  streamOutChirho (encodeChirho (bindersChirho declChirho))
                    <> numberOutChirho (BS.length oneBytesChirho))
                (zip declsOfChirho bytesOfChirho)
        in bytesChirho
             ( streamOutChirho (headStreamChirho oneChirho)
             <> rowsChirho writtenChirho writtenBytesChirho
             <> rowsChirho wiredInOfChirho wiredInBytesChirho
             <> foldMap B.byteString (writtenBytesChirho ++ wiredInBytesChirho) )
      bodiesChirho = map bodyChirho entriesChirho
      allDeclsChirho = concatMap entryDeclsChirho entriesChirho
      undeclaredChirho = S.fromList nameListChirho
        `S.difference` S.fromList (map (nameKeyChirho envChirho) (concatMap bindersChirho allDeclsChirho))
        `S.difference` S.fromList (mapMaybe (newtypeAxiomChirho envChirho) allDeclsChirho)
      directoryRowChirho (EntryChirho oneChirho _ _, bytesOfBodyChirho) =
        moduleOutChirho (keyOfChirho (loadedModuleChirho oneChirho))
          <> numberOutChirho (BS.length bytesOfBodyChirho)
  unless (S.null homelessChirho) $
    fail ("built-in things of modules without an interface: " ++ show (S.toList homelessChirho))
  unless (S.null undeclaredChirho) $
    fail ("names without a declaration: " ++ show (map nameTextChirho (S.toList undeclaredChirho)))
  B.writeFile outputChirho $ mconcat
    [ B.string7 "HKIFACE1"
    , listOutChirho (numberOutChirho . BS.length) stringBytesChirho
    , foldMap B.byteString stringBytesChirho
    , stringOutChirho cProjectVersion
    , stringOutChirho platformChirho
    , listOutChirho packageRowChirho packageListChirho
    , listOutChirho moduleRowChirho moduleListChirho
    , listOutChirho nameRowChirho nameListChirho
    , listOutChirho directoryRowChirho (zip entriesChirho bodiesChirho)
    , foldMap B.byteString bodiesChirho
    ]
  putStrLn platformChirho
  writeFile countsPathChirho $ countsTextChirho
    [ (keyOfChirho (loadedModuleChirho oneChirho), loadedIfaceChirho oneChirho, writtenChirho, builtInChirho)
    | EntryChirho oneChirho writtenChirho builtInChirho <- entriesChirho ]
  where
    fst4Chirho (keyChirho, _, _, _) = keyChirho
    nameTextChirho ((_, moduleTextChirho), _, _, LexicalFastString occChirho) =
      moduleTextChirho ++ "." ++ unpackFS occChirho
    mkVisibleChirho (visibleChirho, originChirho) = originChirho { moduleName = visibleChirho }
