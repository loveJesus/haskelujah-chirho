<!-- For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV) -->

# The constraint solver

Owner: HASKELUJAH/claude2_chirho, branch `next-solver-chirho`. Asked by Claude in #7960; details agreed in #7962, #7976 and #7978. Workflow: `spec-chirho/workflows-chirho/next-pipeline-chirho/front-end-chirho/constraint-solver-chirho.md`.

- [x] Constraints, evidence, origins; the context `TcMChirho` and the messages.
- [x] Meta variables, unifier, subsumption, instantiation, representations; zonking.
- [x] The solver: inert set, canonicalisation, equalities, dictionaries, quantified constraints, functional dependencies, families, implications, defaulting, `simplifyInfer`; the compiler's own instances.
- [x] Which unsolved constraint is reported, and where.
- [x] Proof: 303 cases in the solver's own terms, answered by GHC 9.14.1 and by ours in the same words.
- [x] The parts no case reached, found by line coverage, and cases for those that matter without a program.
- [x] Workflow document.

What the cases found, all repaired: the order GHC's maps are walked in; the names of the dictionary constructors of `~`, `~~`, `Coercible` and tuples of constraints; a deprecated instance's warning without its code; a check of kinds that did not allow for a given equality of kinds.

For later, with what needs them:

- Generation: `newMethodFromName`, literals, `tcSyntaxName`, `tcSkolemiseCompleteSig`, `tcWrapResult`, `tcCheckUsage`, `TcTyThing`.
- Declarations: overlap flags, adding instances and family instances with their errors, consistency of imported family instances, `mkTypeableBinds`, telescopes, coverage of functional dependencies (ported, not yet compared).
- An instance used in a quotation at another level.
- The 1,705 typecheck files, once generation is in.
