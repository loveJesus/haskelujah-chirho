-- For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)
{-# LANGUAGE RebindableSyntax #-}
module Main where
import Prelude (Bool(..), Char, Integer, putStrLn, show)

fromInteger valueChirho = valueChirho
(==) :: Char -> Integer -> Bool
_ == valueChirho = case show valueChirho of
  ['3','4','0','2','8','2','3','6','6','9','2','0','9','3','8','4','6','3','4','6','3','3','7','4','6','0','7','4','3','1','7','6','8','2','1','1','4','6','1'] -> True
  _ -> False

selectChirho :: Char -> Char
selectChirho 340282366920938463463374607431768211461 = 'y'
selectChirho _ = 'n'
main = putStrLn [selectChirho 'a']
