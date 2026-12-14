<!-- For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV) -->

# Primitive interfaces for Next

The leaf crate `haskelujah-prim` supplies the declaration data for two modules of GHC 9.14.1's `ghc-internal`. The Rust compiler and the existing Rust preprocessor suffice for a normal build. GHC, Clang, the release archive and Python are used only to refresh the independent comparison.

```mermaid
flowchart TD
    source_chirho[Vendored primops.txt.pp] --> cpp_chirho[Haskelujah CPP]
    cpp_chirho --> grammar_chirho[Declarations and attribute defaults]
    grammar_chirho --> expand_chirho[AccessOps and vector families in generator order]
    expand_chirho --> types_chirho[Intern type trees and attribute records]
    wired_chirho[Primitive kinds, roles and wired identifiers] --> types_chirho
    types_chirho --> prim_chirho[GHC.Internal.Prim]
    expand_chirho --> wrappers_chirho[GHC.Internal.PrimopWrappers source]
    prim_chirho --> original_chirho[Next checks unit, defining module and namespace]
    original_chirho --> decl_chirho[Resolve declaration by exact occurrence]
    decl_chirho --> telescope_chirho[Check binders in dependency order in TC]
    telescope_chirho --> spine_chirho[Recover levity and representation arguments]
    spine_chirho --> checked_chirho[Checked primitive kind or qualified scheme]
    checked_chirho --> explicit_chirho[Compare the interned representation with GHC]
    api_chirho --> explicit_chirho
    wrappers_chirho --> ordinary_chirho[Ordinary source reader for the compiler unit]
    ordinary_chirho --> names_chirho[Rename imports, bindings and signature variables]
    prim_chirho --> names_chirho
    names_chirho --> written_chirho[Check each written signature in one bounded arena]
    checked_chirho --> written_chirho
    written_chirho --> match_chirho[Compare all exported schemes against the installed interface]
    api_chirho --> match_chirho
    api_chirho[GHC compiler API] --> compare_chirho[Compare signatures, roles, effects and attributes]
    gen_chirho[Original genprimopcode] --> compare_chirho
    prim_chirho --> compare_chirho
    gen_chirho --> bytes_chirho[Compare the whole wrapper module]
    wrappers_chirho --> bytes_chirho
```

## What the reader receives

`OPERATIONS_CHIRHO` follows zero-based PrimOp tag order. Each entry carries the constructor, occurrence, signature, comparison flag, attributes, wrapper membership and optional vector layout. `WIRED_VALUES_CHIRHO` covers the six pseudo-operations and both section operators. `PRIMITIVE_TYPES_CHIRHO` includes `TYPE` and `CONSTRAINT` alongside the type declarations in the input. A type name and a value name have separate lookup paths. Lookup is by exact occurrence after the caller checks the unit and module. No occurrence creates authority in a home module.

The type tree contains source-visible arguments, including function arguments, unboxed tuples, multiplicities on sections and the constraint on `coerce`. Parameter records keep invisible binders, order, dependent kinds and roles. Unseen kinds or representations must block translation. The primitive type declaration and the generator's type variable names carry different information. The kind and role assignments come from `GHC.Builtin.Types.Prim`, the additional wired schemes from `GHC.Types.Id.Make`, and the operation binders from `genprimopcode`. The generator's strictness and optimization expressions stay as text. Nothing evaluates them as Rust.

`WRAPPER_SOURCE_CHIRHO` contains GHC's actual wrapper bodies. Vector operations and `tagToEnum#` have no generated wrapper. The mock bodies in GHC's Haddock output are never read. The caller still has to compile the wrapper source, supply actual evidence at constrained uses, enforce concrete representation constraints at use sites and supply runtime implementations. No primitive receives coded credit from this table.

## Typed declarations

Call `generated_chirho::check_chirho` with one `TypeArenaChirho` shared by the module and an `OriginalNameChirho`. Only a successful result establishes a typed primitive. Name resolution and type checking share one identity check. A home module, a namespace mismatch or an unavailable declaration cannot manufacture a primitive. The table and checker contain no dispatch to a machine operation.

The type checker opens binders in order. It recovers a boxed argument's levity, a function's argument and result representations, and a proxy's kind from the visible types. It checks every reconstructed parameter, including a mutable array's state. Tuple applications carry one hidden runtime representation per field, even when a field uses zero bits. Types with the same representation retain distinct names. `Char#` and `Word#` are an example. A checked `coerce` scheme retains GHC.Internal.Types.Coercible as an obligation.

Dependent binder kinds and bodies share the same substitution when a scheme is instantiated. Kind checking shares work on repeated application nodes for one query only. The next query can see new solver assignments. A depth or allocation failure remains a resource error. Missing support in an ordinary source interface or Core blocks that transition.

## Written wrapper signatures

The typed primitive interface and the Haskell that calls it have distinct checks. Call `generated_chirho::rename_wrappers_chirho` with the actual boot library, its ready text, effective language, lowered module and HIR limits. Only a complete read with every pragma accounted for earns a rename on the ladder. The entry checks that the compiler package plans both generated modules, neither is shadowed by a source file, and the supplied bytes match the generator. The HIR name catalogue holds the complete primitive export set and the existence of `GHC.Internal.Tuple` for an empty import. A qualified import contributes only qualified names. Explicit imports resolve by namespace and occurrence, then intern by the full original name. A module entry without exports cannot supply an open import. A parent list needs the producer's own evidence. The result of this stage cannot serve as a checked interface or as evidence about orphan instances.

The shared syntax tree preserves the difference between parentheses, boxed tuples and unboxed tuples, even at zero or one field. The name-only reader currently requires positive `MagicHash` evidence because the lexer consumes identifier suffixes eagerly. An unboxed tuple type also needs `UnboxedTuples`. `HeaderCheckerChirho` uses Haskell2010's default kind for variables in this subset. An inconsistent provisional binder, a class context or a missing library type blocks the check. A definite mismatch of two fixed kinds remains a type error. The same allocation budget covers all the wrapper signatures and their imported constructor cache.

On 2026-12-14 the reader resolved 734 wrapper bindings, each exported once. The installed `GHC.Internal.PrimopWrappers` interface supplied the independent answer through GHC's API. All 734 schemes including quantified kinds and hidden representation arguments matched, 100,712 bytes in `wrappers-chirho.tsv`. Negative controls cover missing and ambiguous imports, wrong-unit homonyms, qualified names used without qualification, invalid argument kinds, and small budgets. Five temporary changes to the name or tuple checks each failed a test. This comparison establishes the written signatures only. The separate source, pragma, body, evidence and code gates still apply.

## Checking primitive uses in Haskell bodies

`haskelujah_tc_chirho::check_primitive_bodies_chirho` consumes a module renamed with the catalogue. This entry checks signed function definitions, ordinary application, variable and wildcard patterns and unqualified or qualified uses of primitive values. Its result exposes the bindings checked and the bounded arena cost. It has no interface exporter and no executable code. Passing the same HIR to the normal checker without checked dependencies is refused.

```mermaid
flowchart TD
    named_chirho[Renamed Haskell source] --> scopes_chirho[Allocate fresh signature scopes]
    scopes_chirho --> headers_chirho[Check all written headers in one arena]
    headers_chirho --> ordinary_chirho[Ordinary HIR expression and pattern checker]
    names_chirho[Resolve the original of each imported use] --> scheme_chirho[Check and instantiate the actual primitive scheme]
    scheme_chirho --> ordinary_chirho
    ordinary_chirho --> equality_chirho[Solve type and runtime representation equalities together]
    equality_chirho --> uses_chirho[Verify fixed layouts and special application rules]
    equality_chirho -->|failed equation| undo_chirho[Undo value and layout assignments]
    uses_chirho --> checked_chirho[Checked source bodies only]
```

Each fresh value type in this stage has kind `TYPE r` for a fresh `RuntimeRep` variable. Its assignment and the representation equality use the same solver transaction. `Type` denotes `TYPE (BoxedRep Lifted)`. Equality of representations alone cannot make different Haskell types interchangeable. The ordinary lifted-only path keeps its existing kinds.

GHC checks a use of `tagToEnum#` against an enumeration in addition to checking its scheme (GHC.Tc.Gen.App). A polymorphic result, a primitive non-enumeration and an unapplied primitive are all rejected. A declared type whose constructors are still unknown blocks the check. Top-level unlifted bindings are rejected in this subset. Functions may take and return unlifted values. A constrained invocation such as `coerce` needs evidence and remains unsupported.

On December 14 all 734 actual wrapper bodies passed this stage, including higher-order operations and nested representation arguments. The next test uses the same module with one less unit than the measured allocation cost and requires a resource error. In the 42 additional signed cases GHC 9.14.1 accepted 20 and rejected 22. Next agreed on 19 successes and 21 errors. It declined the two uses of `coerce`, one positive and one negative. To reproduce the GHC side in a worktree, run the following command under the shared build lock.

```sh
python3 -I -B crates/haskelujah-next-chirho/src/next_chirho/library_chirho/backend_chirho/generated_chirho/tests_chirho/body-cases-chirho/compare_chirho.py
```

Both compilers read the same test header, parameters, signatures and expressions. The first diagnostic code records GHC's answer. Changing the representation equation, error rollback, top-level check, enumeration check or blocked interface path each broke a control.

## Reproducing the comparison

The input and licence are exact copies from the [GHC 9.14.1 source archive](https://downloads.haskell.org/ghc/9.14.1/ghc-9.14.1-src.tar.xz), SHA-256 `2a83779c9af86554a3289f2787a38d6aa83d00d136aa9f920361dd693c101e77`. Preserve the licence in source and binary distribution materials. The comparison extracts only the six generator source modules into a private temporary directory. The release's generated Lexer.hs uses `tail` and GHC reports GHC-63394 there. The two local Haskell readers compile with warnings as errors.

From the Next worktree, set `GHC_TARBALL_CHIRHO` to the downloaded archive, `ANSWERS_CHIRHO` to a new private directory name and `MAIN_CHIRHO` to the canonical checkout. Use GHC 9.14.1 and the target Clang on PATH.

```sh
python3 -I -B crates/haskelujah-prim-chirho/reference-chirho/compare_chirho.py "$GHC_TARBALL_CHIRHO" --output-chirho "$ANSWERS_CHIRHO"
HASKELUJAH_PRIM_REFERENCE_CHIRHO="$ANSWERS_CHIRHO" "$MAIN_CHIRHO/cargo-chirho" --worktree-chirho "$PWD" --private-temp-chirho -- test --locked --offline -j4 -p haskelujah-prim -p haskelujah-tc -p haskelujah-next --lib
```

Without the environment variable the Rust tests compare the same projections with the eight pinned hashes. For a compiler upgrade, inspect the full differences before changing any hashes. Library and value rows are sorted by occurrence and operation rows follow GHC tag order. Both sides replace variables with binder indices. The surface comparison omits inferred type arguments in applications. The additional `arena-chirho.tsv` comparison reads the actual checked nodes and keeps the hidden arguments, including multiplicities, tuple representations and the kind of the `Coercible` constraint. Its rows are sorted by category and occurrence. Constructor occurrences are compared in their primitive context. The complete bytes of the generated wrapper source are compared separately.

The `exports_chirho` iterator also reproduces all 1,566 names in `GHC.Builtin.Utils.ghcPrimExports`. The comparison asks GHC for the defining unit, module, namespace and occurrence of every export, then sorts both outputs without deduplication. There are 67 type names and 1,499 value names. For an exact term lookup, `term_chirho` retains a primitive's tag and distinguishes wired values. A different owner or namespace cannot borrow this lookup by spelling alone.

On 2026-12-14 all 1,491 operation rows, 67 type rows and eight wired values matched the compiler API. All 1,491 rows of additional generator properties matched. The 734 wrappers matched in all 113,861 bytes. A second comparison with temporary changes to the reference detected the change to a levity-dependent kind at API row 343, a warning policy at attribute row 344 and a function call at wrapper line 11. The release files and committed answers were unchanged.

On 2026-12-14 the checked arena reproduced all 1,566 explicit rows, 166,339 bytes. Sixteen type uses measured under GHC 9.14.1 with `MagicHash`, `UnboxedTuples` and `GHC.Exts` distinguish lifted, boxed unlifted, machine and zero-bit arguments. Seven gave GHC-83865. The corresponding arena controls exercise the applications directly. They do not imply the surface syntax is accepted yet. Three temporary edits retaining an old binder, swapping tuple representations or dropping evidence each failed a control.
