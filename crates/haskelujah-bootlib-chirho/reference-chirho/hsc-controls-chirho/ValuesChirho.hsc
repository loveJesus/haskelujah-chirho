-- For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)
module ValuesChirho where

#include <sys/time.h>
#include <stdint.h>

negativeChirho :: Int
negativeChirho = #const (-5)

largeChirho :: Integer
largeChirho = #const UINT64_MAX

sizeChirho :: Int
sizeChirho = #{size struct timeval}

alignmentChirho :: Int
alignmentChirho = #{alignment int64_t}

offsetChirho :: Int
offsetChirho = #{offset struct timeval, tv_usec}

peekChirho = #{peek struct timeval, tv_sec}
pokeChirho = #{poke struct timeval, tv_usec}
ptrChirho = #{ptr struct timeval, tv_usec}

newtype ValueChirho = ValueChirho Int

#{enum ValueChirho, ValueChirho
 , firstChirho = 1
 , negativeEnumChirho = -2
 , INT32_MAX}

#{enum Int, , plainChirho = 3}
