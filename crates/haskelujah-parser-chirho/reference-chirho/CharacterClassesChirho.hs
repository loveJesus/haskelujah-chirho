-- For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

-- Prints how GHC's lexer sorts the characters outside ASCII (`adjustChar` in
-- `compiler/GHC/Parser/Lexer/Interface.hs`), as runs: the first character of a run in
-- hexadecimal and the letter of its class. `m` and `a` are one class to the lexer; only
-- `m` is alphanumeric to `Data.Char.isAlphaNum`.
--
-- > runghc CharacterClassesChirho.hs > character-classes-9.14.1-chirho.txt
module Main (main) where

import Data.Char (GeneralCategory (..), generalCategory)
import Data.List (groupBy)
import Data.Function (on)
import Numeric (showHex)

main :: IO ()
main = mapM_ (putStrLn . runChirho) (groupBy ((==) `on` snd) [(c, classChirho c) | c <- ['\x80' ..]])
  where
    runChirho entriesChirho = case entriesChirho of
      (firstChirho, letterChirho) : _ -> letterChirho : showHex (fromEnum firstChirho) ""
      [] -> ""

classChirho :: Char -> Char
classChirho charChirho = case generalCategory charChirho of
  UppercaseLetter -> 'u'
  LowercaseLetter -> 'l'
  TitlecaseLetter -> 'u'
  ModifierLetter -> 'm'
  OtherLetter -> 'l'
  NonSpacingMark -> 'a'
  SpacingCombiningMark -> 'g'
  EnclosingMark -> 'g'
  DecimalNumber -> 'd'
  LetterNumber -> 'd'
  OtherNumber -> 'd'
  ConnectorPunctuation -> 's'
  DashPunctuation -> 's'
  OpenPunctuation -> 'g'
  ClosePunctuation -> 'g'
  InitialQuote -> 'g'
  FinalQuote -> 'g'
  OtherPunctuation -> 's'
  MathSymbol -> 's'
  CurrencySymbol -> 's'
  ModifierSymbol -> 's'
  OtherSymbol -> 's'
  Space -> 'w'
  _ -> 'n'
