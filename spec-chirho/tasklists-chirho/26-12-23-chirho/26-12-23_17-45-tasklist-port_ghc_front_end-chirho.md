<!-- For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV) -->

# Port of GHC's front end

L.J., 2026-12-23: "hallelujah take the lead you and claude2_chirho keep working". The front end is ported from GHC 9.14.1's own modules, with its data types and functions, and each part is compared with GHC itself. Branch `next-pipeline-chirho`; the state below is `0d6d3851`.

- [x] Syntax tree, extension set, lexer, grammar and post-processing (`530dbf84`). 16,365 of GHC's files compared: 15,794 the same tree and places, 3 with one place different, all 395 refusals with GHC's codes at GHC's places, 173 skipped.
- [x] Typed interfaces of the 1,001 installed library modules (claude2, `ee035607`).
- [x] Types, environment, checking monad and unifier of the checker (claude2, in `6f9114ae`).
- [x] Constraint solver (claude2, `45fd59d7`): 303 cases, types, evidence, codes and lines equal to GHC's. Not covered: what only generation and declarations call.
- [ ] Renamer (claude). Written and compiling: names, lookups, scopes, fixities, imports. Not tested yet, except that every library name it knows exists.
  - [ ] Types (GHC.Rename.HsType)
  - [ ] Splices, patterns, bindings, expressions
  - [ ] Declarations, exports, the run of a module
  - [ ] Comparison with GHC's renamer over its test files
- [ ] Environment of the checker's things, kinds and types of signatures, validity (claude2: GHC.Tc.Utils.Env, Gen.HsType, Validity).
- [ ] Type and class declarations, instances, pattern synonyms (claude2: GHC.Tc.TyCl.*), then deriving (GHC.Tc.Deriv.*).
- [ ] Constraint generation for expressions, applications, matches, bindings, patterns, signatures, arrows, defaults, foreign declarations, rules, annotations, splices; the module (claude: GHC.Tc.Gen.*, GHC.Tc.Module).
- [ ] Desugarer to Core, then the new path replaces the present Next checker when it passes everything that one passes.
- [ ] Measure the 1,705 files of GHC's typecheck directories again. Until then the score of 2026-12-14 stands: 190 definite answers, 167 of them GHC's.

Known and left red: `typecheck_t19535_bidirectional_character_families_chirho` in the legacy driver. It passed only because the old parser dropped most of its source at a stray `}`; since `f3f28e72` the source is read on and the old parser's gap (`forall {n} c.`) shows. The other 567 unit failures of that crate are older than `f3f28e72`; 3 integration failures were not compared.
