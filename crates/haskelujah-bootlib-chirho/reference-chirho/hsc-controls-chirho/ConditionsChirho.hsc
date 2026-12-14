-- For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)
module ConditionsChirho where

#include "HsBaseConfig.h"
#include <unistd.h>

#if defined(darwin_HOST_OS)
osChirho = "darwin"
#elif defined(linux_HOST_OS)
osChirho = "linux"
#else
osChirho = "other"
#endif

#if __GLASGOW_HASKELL__ >= 914 && defined(HAVE_POLL_H)
newChirho = #const 1
#endif

#if _POSIX_TIMERS > 0
timersChirho = True
#else
timersChirho = False
#endif

#warning a warning, which hsc2hs passes
##if defined(SOMETHING_FOR_GHC_CHIRHO)
cppChirho = 1
##endif
