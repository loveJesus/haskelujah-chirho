{-# LANGUAGE CPP #-}
-- For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)
-- Which packages a source sees version macros of, and what the macros say.
-- workflow: next-pipeline-chirho/sources-chirho/boot-libraries-chirho
module PackageVersionsChirho where

#ifdef MIN_VERSION_rts
#if MIN_VERSION_rts(1,0,3) && !MIN_VERSION_rts(1,0,4)
rtsChirho = VERSION_rts
#endif
#else
rtsChirho = "not seen"
#endif

#ifdef MIN_VERSION_ghc_internal
#if MIN_VERSION_ghc_internal(9,1401,0) && !MIN_VERSION_ghc_internal(9,1401,1)
ghcInternalChirho = VERSION_ghc_internal
#endif
#else
ghcInternalChirho = "not seen"
#endif

#ifdef MIN_VERSION_ghc_prim
#if MIN_VERSION_ghc_prim(0,13,1) && !MIN_VERSION_ghc_prim(0,13,2)
ghcPrimChirho = VERSION_ghc_prim
#endif
#else
ghcPrimChirho = "not seen"
#endif

#ifdef MIN_VERSION_base
baseChirho = VERSION_base
#else
baseChirho = "not seen"
#endif
