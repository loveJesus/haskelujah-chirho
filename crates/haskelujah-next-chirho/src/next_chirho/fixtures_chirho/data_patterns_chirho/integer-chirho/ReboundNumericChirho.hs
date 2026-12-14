-- For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)
{-# LANGUAGE RebindableSyntax #-}
module Main where
import Prelude (Bool(..), Char, putStrLn)

selectChirho :: Char -> Char
selectChirho 0 = 'z'
selectChirho (-2) = 'n'
selectChirho _ = 'x'

data SignChirho = PositiveChirho | NegativeChirho
fromInteger _ = PositiveChirho
negate _ = NegativeChirho
'z' == PositiveChirho = True
'n' == NegativeChirho = True
_ == _ = False

main = putStrLn [selectChirho 'z', selectChirho 'n', selectChirho 'q']
