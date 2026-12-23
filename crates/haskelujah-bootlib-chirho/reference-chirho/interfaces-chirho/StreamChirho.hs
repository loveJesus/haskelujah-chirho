-- For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

-- | What an interface is written as before the shared tables exist: a stream of numbers,
-- strings, names and modules. Two passes read it, one to gather the tables, one to write
-- the bytes with an index in each table's place.
-- workflow: next-pipeline-chirho/sources-chirho/library-interfaces-chirho
module StreamChirho
  ( EncodeChirho(..)
  , StreamChirho
  , TokenChirho(..)
  , nameSpaceChirho
  , numberChirho
  , tagChirho
  , tokensChirho
  , varintChirho
  ) where

import Data.Bits (shiftR, (.&.), (.|.))
import qualified Data.ByteString.Builder as B
import GHC.Data.FastString (FastString, LexicalFastString(..))
import GHC.Types.Name (Name)
import GHC.Types.Name.Occurrence
import GHC.Unit.Types (Module)

data TokenChirho
  = NumberChirho !Integer
  | StringChirho !FastString
  | NameChirho !Name
  | ModuleChirho !Module

-- | A stream, as the function that puts it in front of another.
newtype StreamChirho = StreamChirho ([TokenChirho] -> [TokenChirho])

instance Semigroup StreamChirho where
  StreamChirho firstChirho <> StreamChirho secondChirho =
    StreamChirho (firstChirho . secondChirho)

instance Monoid StreamChirho where
  mempty = StreamChirho id

tokensChirho :: StreamChirho -> [TokenChirho]
tokensChirho (StreamChirho streamChirho) = streamChirho []

numberChirho :: Integral aChirho => aChirho -> StreamChirho
numberChirho valueChirho
  | valueChirho < 0 = error "a negative number in an interface"
  | otherwise = StreamChirho (NumberChirho (toInteger valueChirho) :)

-- | A constructor: its position among its type's constructors, then its fields.
tagChirho :: Integer -> [StreamChirho] -> StreamChirho
tagChirho positionChirho fieldsChirho = numberChirho positionChirho <> mconcat fieldsChirho

-- | Seven bits a byte, the lowest first, the top bit set on every byte but the last.
varintChirho :: Integer -> B.Builder
varintChirho valueChirho
  | valueChirho < 128 = B.word8 (fromInteger valueChirho)
  | otherwise =
      B.word8 (fromInteger (valueChirho .&. 127) .|. 128)
        <> varintChirho (valueChirho `shiftR` 7)

class EncodeChirho aChirho where
  encodeChirho :: aChirho -> StreamChirho

instance EncodeChirho Bool where
  encodeChirho valueChirho = numberChirho (fromEnum valueChirho)

instance EncodeChirho Int where
  encodeChirho = numberChirho

instance EncodeChirho FastString where
  encodeChirho valueChirho = StreamChirho (StringChirho valueChirho :)

instance EncodeChirho LexicalFastString where
  encodeChirho (LexicalFastString valueChirho) = encodeChirho valueChirho

instance EncodeChirho Name where
  encodeChirho valueChirho = StreamChirho (NameChirho valueChirho :)

instance EncodeChirho Module where
  encodeChirho valueChirho = StreamChirho (ModuleChirho valueChirho :)

instance EncodeChirho OccName where
  encodeChirho occChirho =
    let (tagValueChirho, parentChirho) = nameSpaceChirho occChirho
    in tagChirho tagValueChirho [foldMap encodeChirho parentChirho, encodeChirho (occNameFS occChirho)]

instance EncodeChirho aChirho => EncodeChirho [aChirho] where
  encodeChirho itemsChirho =
    numberChirho (length itemsChirho) <> foldMap encodeChirho itemsChirho

instance EncodeChirho aChirho => EncodeChirho (Maybe aChirho) where
  encodeChirho Nothing = tagChirho 0 []
  encodeChirho (Just valueChirho) = tagChirho 1 [encodeChirho valueChirho]

instance (EncodeChirho aChirho, EncodeChirho bChirho) => EncodeChirho (Either aChirho bChirho) where
  encodeChirho (Left valueChirho) = tagChirho 0 [encodeChirho valueChirho]
  encodeChirho (Right valueChirho) = tagChirho 1 [encodeChirho valueChirho]

instance (EncodeChirho aChirho, EncodeChirho bChirho) => EncodeChirho (aChirho, bChirho) where
  encodeChirho (firstChirho, secondChirho) = encodeChirho firstChirho <> encodeChirho secondChirho

instance (EncodeChirho aChirho, EncodeChirho bChirho, EncodeChirho cChirho)
  => EncodeChirho (aChirho, bChirho, cChirho) where
  encodeChirho (firstChirho, secondChirho, thirdChirho) =
    encodeChirho firstChirho <> encodeChirho secondChirho <> encodeChirho thirdChirho

-- | An occurrence's name space, in the order the reader has them. A record field's
-- carries the constructor, or the pattern synonym, the field belongs to.
nameSpaceChirho :: OccName -> (Integer, Maybe FastString)
nameSpaceChirho occChirho
  | Just parentChirho <- fieldOcc_maybe occChirho = (1, Just parentChirho)
  | isVarOcc occChirho = (0, Nothing)
  | isDataOcc occChirho = (2, Nothing)
  | isTvOcc occChirho = (3, Nothing)
  | isTcOcc occChirho = (4, Nothing)
  | otherwise = error "a name space GHC does not have"
