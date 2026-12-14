-- For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)
{-# LANGUAGE NoImplicitPrelude #-}
module NoLeakChirho where
import Prelude (Int, Char)
selectChirho :: Int -> Char
selectChirho 1 = 'a'
selectChirho _ = 'b'
resultChirho = (1 :: Int) == 1
