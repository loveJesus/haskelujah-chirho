{-# LANGUAGE CPP #-}
{-# OPTIONS_GHC -fignore-asserts #-}
-- For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)
-- A source whose own options make GHC ignore assertions, as `-O` does.
-- workflow: next-pipeline-chirho/sources-chirho/boot-libraries-chirho
module AssertsIgnoredChirho where

#ifdef __GLASGOW_HASKELL_ASSERTS_IGNORED__
assertsChirho = "ignored"
#else
assertsChirho = "checked"
#endif
