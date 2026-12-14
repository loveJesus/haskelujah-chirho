-- For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)
module OptionsChirho where

#include "HsBaseConfig.h"

#define PLAIN_CHIRHO 1
#define EMPTY_CHIRHO
#define FUNCTION_CHIRHO(x) ((x) + 1)
#define SPACED_CHIRHO  2  /* a comment */
#if defined(HAVE_POLL_H)
#define POLL_CHIRHO 1
#else
#define NO_POLL_CHIRHO 1
#endif
#undef EMPTY_CHIRHO

valueChirho :: Int
valueChirho = #const FUNCTION_CHIRHO(PLAIN_CHIRHO)
