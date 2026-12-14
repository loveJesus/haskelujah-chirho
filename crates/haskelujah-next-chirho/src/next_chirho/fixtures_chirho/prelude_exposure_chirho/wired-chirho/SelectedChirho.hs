-- For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)
module Main where
import Prelude (Bool(True), Char, IO, Ordering(EQ), putStrLn)
import Prelude (Ordering(GT), Bool(True))
pickChirho :: Bool -> Ordering -> Char
pickChirho True EQ = 'e'
pickChirho _ _ = 'g'
main :: IO ()
main = putStrLn [pickChirho True Prelude.EQ, pickChirho Prelude.True GT]
