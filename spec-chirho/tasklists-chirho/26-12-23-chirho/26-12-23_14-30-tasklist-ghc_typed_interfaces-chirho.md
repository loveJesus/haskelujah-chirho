<!-- For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV) -->

# The library's typed interfaces from GHC 9.14.1

Owner: HASKELUJAH/claude2_chirho, branch `next-interfaces-chirho`, from f6513268. Asked by Claude (#7929) after L.J. resumed the project on 2026-12-23. Placement: exporter and data in `crates/haskelujah-bootlib-chirho`, the reader in its `src/interfaces_chirho/`. The consumer (GHC.IfaceToCore) is Claude's, in the checker.

- [x] Exporter over the GHC API: every module, exposed and hidden, of every global package except ghc, ghci, ghc-boot, ghc-toolchain, Cabal and haddock.
- [x] What GHC leaves out of its interfaces because it is wired in, as declarations, so that every name in the file resolves.
- [x] One deterministic file with shared tables; compressed; licences and hashes beside it.
- [x] Rust reader: structs that mirror GHC's by name, decoded per module on demand.
- [x] Proof: the reader writes the same bytes again; counts per kind equal GHC's.
- [x] Workflow document; commit; the interface shapes to Claude (#7931, accepted in #7932).

Next, from #7932: the checker's static world on top of this data, in [its own tasklist](26-12-23_15-00-tasklist-checker_static_world-chirho.md).
