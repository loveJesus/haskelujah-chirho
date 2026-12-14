-- For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)
module Main where

pickChirho :: [(Int, Int)] -> Char
pickChirho [(0, -1)] = 'n'
pickChirho [(0, 0x2A)] = 'y'
pickChirho _ = 'x'

main :: IO ()
main = putStrLn [pickChirho [(0, -1)], pickChirho [(0, 42)], pickChirho [(7, 42)]]
