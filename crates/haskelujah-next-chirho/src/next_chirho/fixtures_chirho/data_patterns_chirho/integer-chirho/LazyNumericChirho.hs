-- For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)
module Main where

data FlagChirho = PositiveChirho | NegativeChirho | OtherChirho
instance Num FlagChirho where
  (+) _ _ = OtherChirho
  (*) _ _ = OtherChirho
  abs valueChirho = valueChirho
  signum _ = OtherChirho
  fromInteger _ = PositiveChirho
  negate PositiveChirho = NegativeChirho
  negate _ = OtherChirho
instance Eq FlagChirho where
  _ == NegativeChirho = True
  _ == _ = False

selectChirho :: (Num aChirho, Eq aChirho) => aChirho -> Char
selectChirho 1 = 'p'
selectChirho (-2) = 'n'
selectChirho _ = 'x'

neverChirho :: FlagChirho
neverChirho = neverChirho
main = putStrLn [selectChirho neverChirho, selectChirho (1 :: Int)]
