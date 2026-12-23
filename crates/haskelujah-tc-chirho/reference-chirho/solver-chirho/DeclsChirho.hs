-- For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

{-# LANGUAGE DataKinds #-}
{-# LANGUAGE FunctionalDependencies #-}
{-# LANGUAGE QuantifiedConstraints #-}
{-# LANGUAGE RoleAnnotations #-}
{-# LANGUAGE TypeFamilies #-}
{-# LANGUAGE TypeFamilyDependencies #-}
{-# LANGUAGE UndecidableInstances #-}
{-# LANGUAGE UndecidableSuperClasses #-}

-- | What the solver's cases use beside the libraries. GHC compiles this module; the test
-- reads it line by line, so every declaration stands on one line, and none has a body.
-- workflow: next-pipeline-chirho/front-end-chirho/constraint-solver-chirho
module DeclsChirho where

import Data.Coerce (Coercible)
import Data.Kind (Constraint, Type)
import GHC.TypeLits (ErrorMessage (Text), TypeError)

-- Functional dependencies.
class CollectsChirho eChirho cChirho | cChirho -> eChirho
instance CollectsChirho aChirho [aChirho]
instance CollectsChirho Char Word
class BothWaysChirho aChirho bChirho | aChirho -> bChirho, bChirho -> aChirho
instance BothWaysChirho Int Bool
instance BothWaysChirho aChirho bChirho => BothWaysChirho [aChirho] [bChirho]
class PartlyChirho aChirho bChirho cChirho | aChirho bChirho -> cChirho
instance PartlyChirho Int aChirho (Maybe aChirho)

-- Families: open, closed, with a known inverse, and of a function.
type family ElemChirho cChirho
type instance ElemChirho [aChirho] = aChirho
type instance ElemChirho Word = Char
type family IsListChirho aChirho :: Bool where { IsListChirho [aChirho] = 'True; IsListChirho aChirho = 'False }
type family StuckChirho aChirho
type family LoopChirho aChirho
type instance LoopChirho [aChirho] = LoopChirho [aChirho]
type family GrowChirho aChirho
type instance GrowChirho [aChirho] = [GrowChirho [aChirho]]
type family WrapChirho aChirho = rChirho | rChirho -> aChirho
type instance WrapChirho Int = Maybe Bool
type instance WrapChirho Bool = [Int]
type family ApplyChirho (fChirho :: Type -> Type) aChirho
type instance ApplyChirho Maybe aChirho = [aChirho]
type family AllChirho (cChirho :: Type -> Constraint) aChirho :: Constraint
type instance AllChirho cChirho [aChirho] = cChirho aChirho

-- Superclasses: an equality, a family, a circle, a quantified one.
class (ElemChirho cChirho ~ eChirho) => HoldsChirho eChirho cChirho
instance HoldsChirho aChirho [aChirho]
class Ord (ElemChirho cChirho) => SortedChirho cChirho
instance Ord aChirho => SortedChirho [aChirho]
class RoundChirho (StuckChirho aChirho) => RoundChirho aChirho
class (forall bChirho. Eq bChirho => Eq (fChirho bChirho)) => EqLiftChirho (fChirho :: Type -> Type)
instance EqLiftChirho Maybe
class Coercible aChirho bChirho => SameChirho aChirho bChirho
class (Eq aChirho, Show aChirho) => BothChirho aChirho
instance (Eq aChirho, Show aChirho) => BothChirho aChirho

-- Instances that overlap, that go round, and that are refused.
class PickChirho aChirho
instance {-# OVERLAPPABLE #-} PickChirho [aChirho]
instance PickChirho [Int]
class ClashChirho aChirho
instance ClashChirho [aChirho]
instance ClashChirho [Int]
class AnyChirho aChirho
instance {-# INCOHERENT #-} AnyChirho [aChirho]
instance AnyChirho [Int]
class ForeverChirho aChirho
instance ForeverChirho [[aChirho]] => ForeverChirho [aChirho]
class KnotChirho aChirho
instance KnotChirho [aChirho] => KnotChirho (Maybe aChirho)
instance KnotChirho (Maybe aChirho) => KnotChirho [aChirho]
class RefusedChirho aChirho
instance TypeError ('Text "no functions") => RefusedChirho (aChirho -> bChirho)
class GuardedChirho aChirho
instance (aChirho ~ Int) => GuardedChirho (Maybe aChirho)
class OfKindChirho (aChirho :: kChirho)
instance OfKindChirho Int
instance OfKindChirho Maybe

-- A family that gives a function, and a closed one with a known inverse.
type family FunChirho aChirho :: Type -> Type
type instance FunChirho Int = Maybe
type family SwapChirho aChirho = rChirho | rChirho -> aChirho where { SwapChirho Int = Bool; SwapChirho Bool = Int; SwapChirho [aChirho] = [SwapChirho aChirho] }

-- An instance that is not to be used any more.
class OldChirho aChirho
instance {-# DEPRECATED "another took its place" #-} OldChirho Int

-- Data types: made of themselves, with a field that one constructor lacks, and with a field
-- of a type with binders.
type role FixChirho nominal
newtype FixChirho (fChirho :: Type -> Type) = FixChirho (fChirho (FixChirho fChirho))
newtype EndlessChirho = EndlessChirho EndlessChirho
newtype AgeChirho = AgeChirho { yearsChirho :: Int }
data ShapeChirho = CircleChirho { radiusChirho :: Int } | PointChirho
data PolyChirho = PolyChirho { polyChirho :: forall aChirho. aChirho -> aChirho }
data TreeChirho aChirho = LeafChirho | NodeChirho (TreeChirho aChirho) aChirho (TreeChirho aChirho)
