<!-- For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. - John 3:16 (KJV) -->

# Actual-source IO sequencing Chirho

Unit 764 continues the explicit Next interpreter after unit 763. The November candidate and its failed build are retained separately from the December results. Claude owns the main Next integration and Claude2 the hsc2hs work. GPT owns the comparison, primitive interface and project ledger.

The HIR, checker and Next crates forbid unsafe code. The [original candidate](source-candidate-chirho.json) passed the driver's compilation check on source basis `68b490a3`. Its first functional attempt reached a 60-second timeout during compilation, with no test outcomes. The proposed longer attempt never ran.

The library path is the pinned GHC9.14.1 Base declaration group: Functor, Applicative, Monad, their defaults, IO instances, id/const/(.), ap/liftM2 and (<**>). Every instance method remains checked source. Only returnIO, bindIO and thenIO substitute the State#/unboxed-tuple layout; their exact compiler-unit original names and quantified contracts own those bodies. Existing hPutStr'/stdout providers and source print/putStrLn retain unit763's output path.

Installation and compilation ease and the integrated IDE remain product requirements. Existing CLI/package/editor/GUI/LSP/MCP components are retained and need explicit integration and end-to-end validation with the new checker before default-path replacement. Compiler algorithms are implemented in Rust while library declarations remain Haskell source. Any later replacement of C/Cmm runtime helpers is separate work, with no unsafe-code or FFI expansion authorized by this IO sequencing unit.

```mermaid
flowchart TD
  source_chirho[Whole pinned Base bytes] --> spans_chirho[Complete declared spans and inert owned pragmas]
  spans_chirho --> hir_chirho[Class parameter and distinct method-local binders]
  hir_chirho --> kinds_chirho[Infer class-group Type and arrow kinds]
  kinds_chirho --> tc_chirho[Check signatures, superclasses and IO instances]
  tc_chirho --> fields_chirho[Close method-local variables in dictionary fields]
  fields_chirho --> selectors_chirho[Ordinary selectors instantiate each use freshly]
  tc_chirho --> providers_chirho[Alpha-check quantified helper contracts]
  providers_chirho --> core_chirho[Typed IO completion lambdas]
  selectors_chirho --> do_chirho[Known-original Base bind and then]
  do_chirho --> core_chirho
  core_chirho --> entry_chirho[Apply main to the runner-owned world]
  entry_chirho --> complete_chirho[Force lifted IORes, keep its payload lazy]
  complete_chirho --> output_chirho[Existing buffered UTF8 output and sticky total allowance]
```

Ordinary do uses GHC.Internal.Base.(>>=)/(>>) by original identity. Its defining checked interface is a hidden dependency even under NoImplicitPrelude; loading it does not expose return, pure or other lexical Prelude names. In Base itself, helpers resolve the already-declared own selectors instead of introducing a self import. A home spelling of (>>=) cannot capture ordinary do. RebindableSyntax and qualified/recursive/applicative do remain outside this cut.

Statements lower in lexical order. A variable or wildcard bind creates a lambda over the remaining statements, a let scopes its recursive local group over the remainder, and the final statement must be an expression. Refutable binds decline until the source MonadFail route exists. The declaration kind safeguard continues to reject unmodeled higher-kinded data/synonym producers before their consumers can give an order-dependent wrong verdict. Unresolved PolyKinds require Unsupported rather than a guessed Type kind.

```mermaid
flowchart LR
  value_chirho[Construct an IO value] --> inert_chirho[All value and world lambdas remain outside the action case]
  inert_chirho --> run_chirho[Runner supplies World]
  run_chirho --> first_chirho[bindIO or thenIO forces first completion]
  first_chirho --> payload_chirho[bind passes the lazy payload; then discards it]
  payload_chirho --> next_chirho[Apply the continuation to the same opaque world]
  next_chirho --> done_chirho[Final completion]
  first_chirho -->|exception| fail_chirho[Stop; earlier committed output remains]
  next_chirho -->|exception or exhausted total budget| fail_chirho
```

No new output opcode, second string carrier, nested force or output-budget reset is introduced. Each completed hPutStr' commits and clears its own pending buffer; later actions use the same latched machine allowance. A later failure discards only pending text and retains earlier committed text. A returned undefined payload may remain unevaluated at both bind and main completion.

Class kinds finish in superclass dependency order. Haskell2010 defaults each completed group's open kinds to Type; GHC2021 open kinds decline until PolyKinds is modeled. Signature locals follow the same edition boundary. Only explicit forall binders in GHC2021 scope over a method default or value body. A private monomorphic Main entry instantiates the original main scheme without changing recursive uses of that scheme.

Data headers retain conservative open-parameter evidence under GHC2021. Field positions that require Type pin parameters; known constructor positions propagate that evidence through local declarations and checked interfaces. Unresolved higher-kind applications decline. A recursive Haskell2010 nominal group also declines if a non-Type group argument would make its provisional header unsafe. This preserves existing Type uses while preventing a false kind refusal. General PolyKinds, higher-kinded data parameters and parameterized partial synonyms remain outside this cut.

## December 14 comparison

The [reproducible comparison](../reference-chirho/README-chirho.md) reads the original 34 fixtures without edits. GHC 9.14.1 compiled 26 of them. Twenty-one ran successfully and five raised the expected exception. The other eight failed compilation with the expected diagnostics.

At `1c83b9cc` the real CLI (SHA-256 `9e2a5db408fd4d423e8ca590a26c14c376b556687a28e870b74a66f83dc02477`) produced the expected classification for every case. Sixteen ran successfully, four stopped with the expected guest error and committed output, and eight gave the intended rejection. Six remained explicitly unsupported. The full 229-test Next run included the original seven IO tests and the eleven sequencing tests. The CLI comparison covers the interpreter with `--pipeline next`. Native code generation, installation and editor integration need their own results.
