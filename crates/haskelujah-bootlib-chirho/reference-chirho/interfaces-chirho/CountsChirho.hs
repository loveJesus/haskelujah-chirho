-- For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

-- | How many of each thing GHC's interfaces hold, taken from GHC's own values and not
-- from the file, for the reader's test to compare with.
-- workflow: next-pipeline-chirho/sources-chirho/library-interfaces-chirho
module CountsChirho (countsTextChirho) where

import Data.List (intercalate)
import qualified Data.Map.Strict as M

import GHC.Iface.Syntax
import GHC.Unit.Module.ModIface

-- | A module, its interface, the declarations of it that are written, the built-in ones.
type RowChirho = ((String, String), ModIface, [IfaceDecl], [IfaceDecl])

-- | One row a package, then one for all of them.
countsTextChirho :: [RowChirho] -> String
countsTextChirho rowsChirho = unlines $
  "# For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)"
    : intercalate "\t" ("package" : map fst columnsChirho)
    : [ intercalate "\t" (packageChirho : map show totalsChirho)
      | (packageChirho, totalsChirho) <- M.toList perPackageChirho ]
    ++ [intercalate "\t" ("total" : map show (foldr1 (zipWith (+)) (M.elems perPackageChirho)))]
  where
    perPackageChirho = M.fromListWith (zipWith (+))
      [ (packageChirho, [countChirho rowChirho | (_, countChirho) <- columnsChirho])
      | rowChirho@((packageChirho, _), _, _, _) <- rowsChirho ]

columnsChirho :: [(String, RowChirho -> Int)]
columnsChirho =
  [ ("modules", const 1)
  , ("exports", ifaceChirho (length . mi_exports))
  , ("fixities", ifaceChirho (length . mi_fixities))
  , ("warnings", ifaceChirho (warningsChirho . mi_warns))
  , ("ids", \(_, _, writtenChirho, _) -> length (filter isIdChirho writtenChirho))
  , ("ids_left_out", \(_, interfaceChirho, writtenChirho, _) ->
      length (mi_decls interfaceChirho) - length writtenChirho)
  , ("data", declsChirho (\declChirho -> case declChirho of IfaceData {} -> 1; _ -> 0))
  , ("constructors", declsChirho (length . constructorsChirho))
  , ("fields", declsChirho (sum . map (length . ifConFields) . constructorsChirho))
  , ("synonyms", declsChirho (\declChirho -> case declChirho of IfaceSynonym {} -> 1; _ -> 0))
  , ("families", declsChirho (\declChirho -> case declChirho of IfaceFamily {} -> 1; _ -> 0))
  , ("classes", declsChirho (\declChirho -> case declChirho of IfaceClass {} -> 1; _ -> 0))
  , ("methods", declsChirho (\declChirho -> length [() | IfaceClass { ifBody = IfConcreteClass { ifSigs = sigsChirho } } <- [declChirho], _ <- sigsChirho]))
  , ("associated", declsChirho (\declChirho -> length [() | IfaceClass { ifBody = IfConcreteClass { ifATs = familiesChirho } } <- [declChirho], _ <- familiesChirho]))
  , ("axioms", declsChirho (\declChirho -> case declChirho of IfaceAxiom {} -> 1; _ -> 0))
  , ("patterns", declsChirho (\declChirho -> case declChirho of IfacePatSyn {} -> 1; _ -> 0))
  , ("built_in", \(_, _, _, builtInChirho) -> length builtInChirho)
  , ("instances", ifaceChirho (length . mi_insts))
  , ("family_instances", ifaceChirho (length . mi_fam_insts))
  , ("complete", ifaceChirho (length . mi_complete_matches))
  , ("defaults", ifaceChirho (length . mi_defaults))
  ]
  where
    ifaceChirho countChirho (_, interfaceChirho, _, _) = countChirho interfaceChirho
    isIdChirho declChirho = case declChirho of IfaceId {} -> True; _ -> False
    -- Built-in declarations have a column of their own.
    declsChirho countChirho = ifaceChirho (sum . map (countChirho . snd) . mi_decls)
    warningsChirho (IfWarnAll _) = 1
    warningsChirho (IfWarnSome declarationsChirho exportsChirho) =
      length declarationsChirho + length exportsChirho
    constructorsChirho declChirho = case declChirho of
      IfaceData { ifCons = consChirho } -> visibleIfConDecls consChirho
      _ -> []
