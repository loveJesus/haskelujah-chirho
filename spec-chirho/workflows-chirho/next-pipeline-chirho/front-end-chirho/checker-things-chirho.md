<!-- For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV) -->

# Next: what the type checker knows before it checks anything

`crates/haskelujah-tc-chirho/src/checker_chirho/` is the checker ported from GHC 9.14.1. This document is about its static world: types, the things declarations make, and the environment that brings in the libraries. The unifier and the solver stand on it. GHC's names are kept, with our suffix, and each file names the GHC file it is from.

| Directory | From GHC | What it is |
|---|---|---|
| `types_chirho/` | `Core/TyCo/*`, `Core/Type.hs`, `Types/Var.hs`, `Tc/Utils/TcType.hs` | Types, kinds and type variables: building, taking apart, comparing, substituting, tidying |
| `things_chirho/` | `Core/TyCon.hs`, `DataCon.hs`, `Class.hs`, `PatSyn.hs`, `Predicate.hs`, `Coercion/Axiom.hs`, `Tc/TyCl/Build.hs` | Type constructors, data constructors, classes, pattern synonyms, axioms, ids; constraints as types |
| `environment_chirho/` | `IfaceToCore.hs`, `Iface/Load.hs`, `Core/Unify.hs`, `InstEnv.hs`, `FamInstEnv.hs`, `RoughMap.hs`, `Builtin/Types/Literals.hs` | What a name stands for; instances of classes and families, and choosing among them |

## From a name to a thing

```mermaid
flowchart TD
  A["lookup_global_chirho(name)<br/>global_chirho.rs"] --> B{"A thing of the program?"}
  B -->|yes| H["add_home_things_chirho put it there"]
  B -->|no| C["load_interface_chirho(module): the library's interface, read once"]
  C --> D["Its names lead to their declarations;<br/>its instances go into the instance environments,<br/>by class and the heads of their arguments"]
  D --> E["tc_iface_decl_chirho: this one declaration<br/>iface_to_core_chirho.rs, iface_types_chirho.rs"]
  E --> F["A thing whose fields are lazy: kind, right-hand side,<br/>constructors, methods, superclasses<br/>lazy_chirho.rs"]
  F --> G["Registered before any field is looked at"]
  G -->|a field is looked at| A
```

A class, its type constructor and the constructor of its dictionaries mention each other. GHC ties that knot by laziness, and so does this: a thing is registered under its name first, and its fields are converted when somebody looks at them. Nothing holds the environment's borrow while a field is converted.

The names GHC derives (`$WJust`, `N:Sum`, `C:Eq`, `$p1Ord`) are not looked up. They are found in the thing they belong to.

The orphan instances of a module are only there once the module is loaded. Whoever handles imports loads the modules an interface lists in `dep_orphs_chirho` and `dep_finsts_chirho`, and passes the visible ones in `InstEnvsChirho`.

## Types

A `TypeChirho` is a `Copy` handle to a shared node: types built alike are the same node.

- `same_chirho` asks whether they are one node, which settles most questions of equality. `eq_type_chirho` is GHC's `eqType`: it looks through synonyms and bound variables' names. There is no `==`, so that nobody uses the one for the other.
- `mk_ty_con_app_chirho` makes a saturated arrow a `FunTyChirho` and `TYPE LiftedRep` the synonym `Type`, as GHC does.
- Each node says whether it mentions a meta variable, a binder or a type family, so zonking and matching skip whole subtrees. `TyCoMapperChirho` is the way to map over a type.
- `TyVarChirho`, `TyConChirho`, `DataConChirho`, `ClassChirho`, `PatSynChirho` and `IdChirho` are `Copy` handles too, equal by the unique of their name.

Nodes and things live as long as the process. `interned_types_chirho` counts the nodes, for whoever bounds a run.

## Choosing an instance

```mermaid
flowchart TD
  A["lookup_inst_env_chirho(class, types)<br/>inst_env_chirho.rs"] --> B["RoughMapChirho: the candidates by the heads<br/>of the arguments, without looking at the instances"]
  B --> C["tc_match_tys_chirho: the instances that match<br/>unify_chirho.rs"]
  B --> D["tc_unify_tys_fg_chirho: those that may match<br/>once more is known"]
  C --> E["prune_overlapped_matches_chirho:<br/>the more specific one, where one of the two allows it"]
  E --> F["matches, potential unifiers, what Safe Haskell forbids"]
  D --> F
```

```mermaid
flowchart TD
  A["reduce_ty_fam_app_maybe_chirho(family, arguments)<br/>fam_inst_env_chirho.rs"] --> B{"What kind of family?"}
  B -->|open| C["lookup_fam_inst_env_chirho"]
  B -->|closed| D["choose_branch_chirho: the first equation that matches,<br/>if the incompatible ones before it are apart"]
  B -->|built in| E["try_match_fam_chirho<br/>literal_families_chirho.rs"]
```

`top_normalise_type_chirho` and `normalise_type_chirho` repeat this, and open newtypes.

## What is different from GHC

| | |
|---|---|
| No coercions | There is no `CastTy` or `CoercionTy`, and reducing a family gives the type without its evidence. No library declaration has either; a program that needs one in a type is refused. |
| Strict fields' coercions | An unpacked field's coercion to its representation is not kept. |
| A bound on powers | `2 ^ n` in a type is computed up to 2^27 bits. A longer one stays as it is; GHC would run out of memory. |
| Left out | The type variables of a constructor that must have a concrete representation, and unification that ignores multiplicities, which only rewrite rules use. |

## Proof

`environment_chirho/tests_chirho/`:

- `round_trip_chirho.rs` converts each of the 20,712 declarations of the libraries' 1,001 modules to a thing and back, and gets what GHC wrote. What an interface says and the checker drops is counted: 50 coercions of unpacked fields, 15 pairs of parentheses in `MINIMAL` pragmas, the spelling of 87 `CTYPE` pragmas. 14 declarations have GHC's `TYPE LiftedRep` for `Type`.
- `library_facts_chirho.rs` compares what the checker works out with what GHC wrote: which constructors have wrappers, which instances are orphans and where they are filed, which equations of closed families are incompatible. Every instance is found by its own head, and every term's type has the kind of a type.
- `instances_chirho.rs`, `families_chirho.rs` and `unify_chirho.rs` have the examples of GHC's notes and documentation: overlap in every order, families, literals, matching, being apart.
