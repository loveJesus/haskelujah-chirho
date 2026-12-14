-- For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)
{-# LANGUAGE CPP #-}
-- A comment with #const 1 in it, which hsc2hs leaves alone.
{- A block comment with #size int in it, {- nested -} as well. -}
module TextShapesChirho where

#include <stdint.h>

hashChirho :: String
hashChirho = "a # in a string, and ## too"

charChirho :: Char
charChirho = '#'

escapedChirho :: Int
escapedChirho = 1 ## 2

inlineChirho :: Int
inlineChirho = #{const 40 + 2} + #const 1

joinedChirho :: Int
joinedChirho = #const 1 + \
  2
#if defined(darwin_HOST_OS)
takenChirho :: Int
takenChirho = 1
#else
untakenChirho :: Int
untakenChirho = 2
#endif
{-# LINE 100 "Else\where?Chirho.hs" #-}
movedChirho :: Int
movedChirho = #const 7
{-# COLUMN 9 #-}
lastChirho :: Int
lastChirho = #size int32_t
