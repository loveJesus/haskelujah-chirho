-- For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

-- Prints GHC's language extensions as this crate reads them:
--
-- > extension <constructor> <name GHC prints> <other names it takes>...
-- > implies <constructor> +<turned on> -<turned off>...
-- > language <edition> <constructor>...
--
-- Run it with the GHC whose table is wanted:
--
-- > ghc -package ghc -package ghc-boot-th -e main ExtensionTableChirho.hs > extensions-9.14.1-chirho.txt
module Main (main) where

import Data.List (sort)
import GHC.Driver.DynFlags (languageExtensions)
import GHC.Driver.Flags
import GHC.LanguageExtensions.Type (Extension)

main :: IO ()
main = do
  mapM_ extensionChirho [minBound .. maxBound]
  mapM_ impliesChirho [minBound .. maxBound]
  mapM_ languageChirho [minBound .. maxBound]
  where
    lineChirho = putStrLn . unwords
    extensionChirho extChirho =
      lineChirho ("extension" : show extChirho : map snd (extensionNames extChirho))
    impliesChirho extChirho =
      case [onOffChirho effectChirho | (fromChirho, effectChirho) <- impliedXFlags, fromChirho == extChirho] of
        [] -> pure ()
        effectsChirho -> lineChirho ("implies" : show extChirho : effectsChirho)
    onOffChirho (On extChirho) = '+' : show extChirho
    onOffChirho (Off extChirho) = '-' : show extChirho
    languageChirho langChirho =
      lineChirho ("language" : show langChirho : sort (map show (languageExtensions (Just langChirho) :: [Extension])))
