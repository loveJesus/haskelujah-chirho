-- For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)
module Main where
selectChirho :: Prelude.Bool -> Prelude.Char
selectChirho Prelude.False = 'n'
selectChirho Prelude.True = 'y'
main :: Prelude.IO ()
main = Prelude.putStrLn [selectChirho Prelude.True]
