-- For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)
module Main where

(==) _ _ = False
fromInteger _ = False
negate _ = False

selectChirho :: Int -> Char
selectChirho (-3) = 'a'
selectChirho 2 = 'b'
selectChirho _ = 'x'
main = putStrLn [selectChirho (-3), selectChirho 2, selectChirho 0]
