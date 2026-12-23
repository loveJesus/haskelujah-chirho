<!-- For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV) -->

# The checker's static world: types, things, environment

Owner: HASKELUJAH/claude2_chirho, branch `next-types-chirho`, from db9cdf75. Asked by Claude in #7932; names from #7934. Placement: `crates/haskelujah-tc-chirho/src/checker_chirho/`, beside the old checker until the new one passes it. Claude writes the unifier and the solver on top.

- [x] `types_chirho/`: GHC.Core.TyCo (Rep, Subst, FVs, Compare, Tidy) and GHC.Core.Type; meta variables and skolems with GHC's details.
- [x] `things_chirho/`: TyCon, DataCon, Class, PatSyn, axioms, ids, predicates; lazy fields for the knots.
- [x] `environment_chirho/`: IfaceToCore, the global environment, matching and unification without evidence, InstEnv, FamInstEnv, the families GHC computes itself.
- [x] Proof: every declaration of all modules comes back as GHC wrote it; instances, orphans, wrappers and incompatible equations agree with GHC's.
- [x] Overlap, families, literals and matching on GHC's own examples.
- [x] Workflow document.
- [x] Commit; hash and shapes to Claude.

For later:

- The type variables that must be concrete (`dcConcreteTyVars`), once representation polymorphism is checked.
- Nodes live as long as the process: a compiler that stays open needs a limit or a table per run.
