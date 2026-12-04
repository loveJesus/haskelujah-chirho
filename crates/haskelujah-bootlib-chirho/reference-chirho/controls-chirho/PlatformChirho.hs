{-# LANGUAGE CPP #-}
-- For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)
-- What a source sees of the platform, of GHC's version and of the configured headers,
-- with no option of its own.
-- workflow: next-pipeline-chirho/sources-chirho/boot-libraries-chirho
module PlatformChirho where

#include "MachDeps.h"
#include "HsBaseConfig.h"

#ifdef __ASSEMBLER__
assemblerChirho = __ASSEMBLER__
#else
assemblerChirho = "not defined"
#endif

#if defined(darwin_HOST_OS) && defined(aarch64_HOST_ARCH)
hostChirho = "aarch64-darwin"
#endif
#if defined(darwin_BUILD_OS) && defined(aarch64_BUILD_ARCH)
buildChirho = "aarch64-darwin"
#endif
#if defined(linux_HOST_OS) || defined(mingw32_HOST_OS) || defined(x86_64_HOST_ARCH)
otherHostChirho = ()
#endif

#if defined(__PIC__) && defined(__FMA__) && defined(__GLASGOW_HASKELL_TH__)
codeChirho = (__PIC__, __FMA__, __GLASGOW_HASKELL_TH__)
#endif
#if __IO_MANAGER_MIO__
mioChirho = __IO_MANAGER_MIO__
#endif
#ifdef __IO_MANAGER_WINIO__
winioChirho = ()
#endif
#ifdef __GLASGOW_HASKELL_ASSERTS_IGNORED__
assertsIgnoredChirho = ()
#endif

#if __GLASGOW_HASKELL__ == 914 && MIN_VERSION_GLASGOW_HASKELL(9,14,1,0) && !MIN_VERSION_GLASGOW_HASKELL(9,14,2,0)
glasgowChirho = (__GLASGOW_HASKELL__, __GLASGOW_HASKELL_PATCHLEVEL1__, __GLASGOW_HASKELL_FULL_VERSION__)
#endif

#ifdef BIGNUM_NATIVE
bignumChirho = "native"
#else
bignumChirho = "not said"
#endif

wordChirho = (WORD_SIZE_IN_BITS, SIZEOF_HSWORD, ALIGNMENT_HSWORD)
typesChirho = (HTYPE_INT, HTYPE_SIZE_T, HTYPE_CHAR, HTYPE_DOUBLE)
valuesChirho = (CONST_EAGAIN, CONST_SIGINT, CONST_O_BINARY)
#if defined(HAVE_KQUEUE) && defined(HAVE_POLL) && !defined(HAVE_EPOLL)
eventsChirho = "kqueue and poll"
#endif
