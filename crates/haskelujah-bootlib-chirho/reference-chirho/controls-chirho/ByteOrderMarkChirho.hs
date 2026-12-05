{-# LANGUAGE CPP #-}
-- For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)
-- A source that starts with a byte order mark. GHC drops the mark before it reads the
-- header, and clang drops it before it reads the first line.
-- workflow: next-pipeline-chirho/sources-chirho/boot-libraries-chirho
module ByteOrderMarkChirho where

#define MARKED 3
markedChirho = MARKED
