-- For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)
{-# OPTIONS_GHC -Wall -Werror #-}

-- This program calls the release's own parser and vector generator.
-- The runtime compiler API supplies types and effects in PrimReferenceChirho.
module AttributesChirho (main) where

import Data.Char (isSpace)
import Data.List (dropWhileEnd, intercalate)
import qualified Main as GeneratorChirho
import qualified Parser as ParserChirho
import qualified Syntax as SyntaxChirho
import System.Environment (getArgs)

renderChirho :: SyntaxChirho.Option -> String
renderChirho optionChirho = case optionChirho of
    SyntaxChirho.OptionFalse{} -> "False"
    SyntaxChirho.OptionTrue{} -> "True"
    SyntaxChirho.OptionInteger _ countChirho -> show countChirho
    SyntaxChirho.OptionString _ textChirho -> dropWhileEnd isSpace (dropWhile isSpace textChirho)
    SyntaxChirho.OptionDefinedBits bitsChirho -> maybe "-" show bitsChirho
    SyntaxChirho.OptionCanFailWarnFlag warningChirho -> show warningChirho
    _ -> error "unexpected attribute form"

-- Quote embedded record separators to keep one row per operation.
cellChirho :: String -> String
cellChirho = concatMap escapeChirho
  where
    escapeChirho '\t' = "\\t"
    escapeChirho '\n' = "\\n"
    escapeChirho '\\' = "\\\\"
    escapeChirho charChirho = [charChirho]

rowChirho :: [SyntaxChirho.Option] -> SyntaxChirho.Entry -> String
rowChirho defaultsChirho entryChirho =
  let (constructorChirho, nameChirho, overridesChirho) = case entryChirho of
        SyntaxChirho.PrimOpSpec { SyntaxChirho.cons = tagChirho, SyntaxChirho.name = opChirho,
                                  SyntaxChirho.opts = optsChirho } -> (tagChirho, opChirho, optsChirho)
        SyntaxChirho.PrimVecOpSpec { SyntaxChirho.cons = tagChirho, SyntaxChirho.name = opChirho,
                                     SyntaxChirho.opts = optsChirho } -> (tagChirho, opChirho, optsChirho)
        _ -> error "expected an operation"
      optionsChirho = overridesChirho ++ defaultsChirho
      getChirho keyChirho =
        case SyntaxChirho.lookup_attrib keyChirho optionsChirho of
          Nothing -> error ("missing primitive attribute " ++ keyChirho)
          Just valueChirho -> renderChirho valueChirho
      keysChirho = ["can_fail_warning", "commutable", "code_size", "work_free",
                    "cheap", "strictness", "deprecated_msg", "div_like", "defined_bits"]
      rowCellsChirho = constructorChirho : nameChirho : map getChirho keysChirho
  in intercalate "\t" (map cellChirho rowCellsChirho)

main :: IO ()
main = getArgs >>= dispatchChirho

dispatchChirho :: [String] -> IO ()
dispatchChirho ["--make-haskell-wrappers"] = GeneratorChirho.main
dispatchChirho [] = do
  sourceChirho <- getContents
  case ParserChirho.parse sourceChirho of
    Left errorChirho -> error (show errorChirho)
    Right (SyntaxChirho.Info defaultsChirho entriesChirho) ->
      let operationsChirho = filter SyntaxChirho.is_primop entriesChirho
      in mapM_ (putStrLn . rowChirho defaultsChirho)
           (concatMap GeneratorChirho.desugarVectorSpec operationsChirho)
dispatchChirho _ = error "expected --make-haskell-wrappers or no arguments"
