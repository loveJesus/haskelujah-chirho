-- For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)
module MissingEqualityChirho where

data TokenChirho = TokenChirho
instance Num TokenChirho where
  (+) _ _ = TokenChirho
  (*) _ _ = TokenChirho
  abs valueChirho = valueChirho
  signum _ = TokenChirho
  fromInteger _ = TokenChirho
  negate _ = TokenChirho

selectChirho :: TokenChirho -> Char
selectChirho 1 = 'a'
selectChirho _ = 'b'
