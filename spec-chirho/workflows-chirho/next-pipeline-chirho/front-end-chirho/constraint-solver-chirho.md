<!-- For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV) -->

# Next: how constraints are solved and what is reported

The checker collects constraints while it walks the program, and solves them afterwards. This is GHC 9.14.1's solver, ported function by function into `crates/haskelujah-tc-chirho/src/checker_chirho/`. GHC's names are kept, with our suffix, and each file names the GHC file it is from. [What it stands on](checker-things-chirho.md) has its own document.

| Directory | From GHC | What it is |
|---|---|---|
| `monad_chirho/` | `Tc/Types.hs`, `Tc/Utils/Monad.hs`, `Tc/Errors/Types.hs` | The context `TcMChirho`, scopes and levels, messages with GHC's codes |
| `constraint_chirho/` | `Tc/Types/{Constraint,Evidence,Origin,CtLoc}.hs` | Constraints, their evidence, and where they are from |
| `utils_chirho/` | `Tc/Utils/{TcMType,Unify,Instantiate,Concrete}.hs` | Unifier, subsumption, instantiation, skolemisation, generalisation |
| `zonk_chirho/` | `Tc/Zonk/TcType.hs` | Solved variables replaced |
| `solver_chirho/` | `Tc/Solver.hs`, `Tc/Solver/*` | The solver |
| `instance_chirho/` | `Tc/Instance/{Class,Family,FunDeps}.hs` | Instances, those of the compiler too, and functional dependencies |
| `error_chirho/` | `Tc/Errors.hs`, `Tc/Errors/Ppr.hs` | Which of the unsolved constraints is reported, and where |

## The context

`TcMChirho` is GHC's reader monad as a `Copy` handle to three environments: the run (`TcTopEnvChirho`), the module (`TcGblEnvChirho`) and the scope (`TcLclEnvChirho`). A new scope is a new `TcLclEnvChirho` on the stack and a new handle. What changes is in cells inside. `capture_constraints_chirho` gives an action its own bag of wanted constraints, and `push_level_chirho` one level more.

## From constraints to evidence and errors

```mermaid
flowchart TD
  A["The program is walked"] -->|"unify_type_chirho settles what it can"| B["Wanted constraints, those of an inner scope<br/>in an implication with its skolems and givens"]
  B --> C["simplify_infer_chirho<br/>a binding without a signature"]
  B --> D["simplify_top_chirho<br/>what is left at the top"]
  C --> E["solve_wanteds_chirho"]
  D --> E
  E --> F["solve_simple_wanteds_chirho"]
  F --> G["solve_nested_implications_chirho:<br/>givens first, then what is wanted below them"]
  G --> H{"A variable of this level solved,<br/>or superclasses to add?"}
  H -->|"yes, four rounds at most"| F
  H -->|no| I["What is left"]
  I -->|"at the top"| J["try_defaulting_chirho: variables of kinds, classes,<br/>unsatisfiable givens"]
  I -->|"of a binding"| K["decide_quantification_chirho:<br/>which variables and constraints the type gets"]
  J --> L["report_unsolved_chirho: only the errors<br/>that do not follow from another"]
```

## One constraint

```mermaid
flowchart TD
  A["solve_one_chirho takes the next one:<br/>equalities first"] --> B{"What is it?"}
  B -->|"C t"| C["solve_dict_nc_chirho<br/>dictionary_chirho/"]
  B -->|"s ~ t"| D["solve_equality_chirho<br/>equality_chirho/"]
  B -->|"c t, or a stuck family"| E["solve_irred_chirho"]
  B -->|"forall a. c => d"| F["solve_for_all_nc_chirho<br/>quantified_chirho.rs"]
  C --> G["Arguments rewritten by the inert equalities<br/>rewrite_chirho.rs"]
  G --> H["The same constraint among the inert ones?"]
  H --> I["match_class_inst_chirho: a quantified given,<br/>an instance of the compiler, a declared one"]
  I --> J["Functional dependencies give equalities"]
  D --> K["can_eq_nc_chirho takes both sides apart"]
  K --> L["eq_finish_chirho: a variable is unified,<br/>or the equality becomes inert"]
  L -->|"an inert one can now be rewritten"| M["kick_out_rewritable_chirho puts it<br/>back on the work list"]
  M --> A
  J -->|"what an instance needs"| A
```

## What is different from GHC

| | |
|---|---|
| No coercions | An equality's evidence says which holes it rests on and nothing else. Wherever GHC passes `~`, `~~` or `Coercible` as a dictionary there is one here, so arities are equal. |
| Kinds that differ | GHC puts a cast on one side. There are no casts here. For a given, the equality of the kinds is taken in first and then that of the types. For a wanted, the kinds are rewritten by the givens or unified; failing both, it waits as an irreducible constraint (`HeteroKindsReasonChirho`) and is taken up again when the kinds' equality is solved. If that never happens the kinds' equality is the one reported. |
| What cannot be satisfied | GHC boxes the evidence from an `Unsatisfiable` given to make it well-kinded Core. Here it is a form of its own, `EvExprChirho::UnsatisfiableChirho`. |
| Left out | Type-checker plugins. In the messages, whatever only the prose needs: relevant bindings, fitting names for holes, similar instances. The instances a module infers to be unsafe are not recorded. |
| Open | An instance used within a quotation at another level is not refused yet. |

A warning is recorded with its code whether its flag is on or not; whoever prints it decides. `TcTopEnvChirho` has GHC's limits: givens' superclasses are expanded 3 times, wanted ones once, 200 reductions, 4 rounds.

## The order of things

Which error comes first, and in which order an inferred context is written, depends on the order GHC's maps are walked. `DVarEnv` and `TcAppMap` walk by the last change, not by the key: adding under a key that is there keeps its place, altering it moves it to the end. `partitionDicts` and its like build the map anew whenever something is kicked out, which turns the order around. `inert_chirho/app_map_chirho.rs` and `inert_set_chirho.rs` do the same.

## Proof

`solver_chirho/tests_chirho/` runs the 303 cases of `reference-chirho/solver-chirho/cases-chirho/` and compares every line with GHC's: the type each variable gets, the evidence of each wanted constraint, the inferred types, and the code and line of each error and warning. `common-chirho.txt` says how cases are written, and what they all import. A case is written in the solver's own terms:

```text
# a dictionary from the givens
skolem forall a. Ord a =>
  want Eq [a]
```

`SolverOracleChirho.hs` runs the same files through GHC's own functions and writes `answers-chirho/`. To add a case, write it down, then in `crates/haskelujah-tc-chirho/reference-chirho/solver-chirho/`:

```sh
ghc -package ghc -package containers SolverOracleChirho.hs -outputdir /tmp/oracle -o /tmp/solver-oracle
/tmp/solver-oracle "$(ghc --print-libdir)"
```

`DeclsChirho.hs` declares what the cases need beside the libraries. GHC compiles it, and the test reads it line by line. `SOLVER_CASE_CHIRHO=<part of a title>` runs only the cases with such a title and prints the messages in full.
