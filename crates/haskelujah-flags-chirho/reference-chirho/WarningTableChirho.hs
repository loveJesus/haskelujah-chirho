-- For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

-- Prints GHC's warning flags as this crate reads them, a line for each: the constructor
-- without its `Opt_Warn`, the words after `-W`, and which of GHC's sets have it.
--
-- Run it with the GHC whose table is wanted:
--
-- > ghc -package ghc -package ghc-boot-th -e main WarningTableChirho.hs > warnings-9.14.1-chirho.txt
module Main (main) where

import Data.List (intercalate)
import Data.List.NonEmpty (toList)
import GHC.Driver.Flags

main :: IO ()
main = mapM_ (putStrLn . lineChirho) [minBound .. maxBound]

lineChirho :: WarningFlag -> String
lineChirho flagChirho =
  unwords
    [ drop (length "Opt_Warn") (show flagChirho)
    , intercalate "," (toList (warnFlagNames flagChirho))
    , intercalate "," [nameChirho | (nameChirho, setChirho) <- setsChirho, flagChirho `elem` setChirho]
    ]
  where
    setsChirho =
      [ ("default", standardWarnings)
      , ("extra", minusWOpts)
      , ("all", minusWallOpts)
      , ("compat", minusWcompatOpts)
      ]
