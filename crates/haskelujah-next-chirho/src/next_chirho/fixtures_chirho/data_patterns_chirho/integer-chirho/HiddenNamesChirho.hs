-- For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)
{-# LANGUAGE NoImplicitPrelude #-}
module Main where
import Prelude (Int, Char, putStrLn)

selectChirho :: Int -> Int -> Char
selectChirho 0 _ = 'z'
selectChirho _ 1 = 'o'
selectChirho _ _ = 'x'
main = putStrLn [selectChirho 0 1, selectChirho 7 1, selectChirho 2 7]
