<!-- For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV) -->

# Next: the libraries' typed interfaces, from GHC itself

A program's first import needs the types of a library this compiler does not compile yet. The interfaces of every library that comes with GHC 9.14.1 are therefore taken from GHC, once, and embedded in `haskelujah-bootlib`. They let the checker check programs now, and they are what our own compile of the same library sources is compared with later.

The file has 1,001 modules of 37 packages, exposed and hidden: everything GHC installs but GHC itself, its build tools, Cabal and Haddock. It is 4.2 MB, 612 KB compressed.

## Making the file

```mermaid
flowchart TD
  A["reference-chirho/interfaces-chirho/pack_interfaces_chirho.py<br/>GHC 9.14.1 only"] --> B["Compiles and runs ExportInterfacesChirho.hs,<br/>a program over GHC's API"]
  B --> C["loadModulesChirho: GHC's readIface for every module;<br/>GHC's own static interface for GHC.Internal.Prim<br/>ModulesChirho.hs"]
  C --> D["neededIdChirho: leave out ids only unfoldings lead to"]
  D --> E["wiredInDeclsChirho: the declarations GHC has built in<br/>and leaves out of its interfaces, by closure"]
  E --> F["Streams of numbers, strings, names and modules<br/>EncodeTypeChirho.hs, EncodeSyntaxChirho.hs"]
  F --> G["Shared tables, the most used first; every name must have a declaration,<br/>or the export fails"]
  G --> H["interfaces-chirho/ghc-9.14.1-aarch64-apple-darwin-chirho.iface.zz"]
  C --> I["CountsChirho.hs: how many of each thing GHC has<br/>interfaces-chirho/counts-chirho.tsv"]
  A --> J["interfaces-chirho/LICENSES-chirho.txt, SHA256SUMS-chirho"]
```

The same GHC installation gives the same bytes. The interfaces are one target's: `unix`, the event manager and the C types differ between systems, so another target needs one run on a machine of that target. The file names its target.

## Reading it

```mermaid
flowchart TD
  A["LibraryInterfacesChirho::embedded_chirho<br/>tables_chirho.rs"] --> B["Unpacked once: strings, packages, modules, names,<br/>where each module stands"]
  B --> C["interface_chirho(module): ModIfaceChirho, with exports, fixities, warnings,<br/>instances, family instances, COMPLETE sets, orphan modules"]
  C --> D["mi_decls_chirho, wired_in_chirho: for each declaration,<br/>the names it binds and where it stands"]
  D --> E["decl_chirho(index): one IfaceDeclChirho, read when<br/>one of its names is looked up"]
  E --> F["GHC.IfaceToCore, in the checker:<br/>front-end-chirho/checker-things-chirho.md"]
```

`types_chirho.rs` is `GHC.Iface.Type` and `syntax_chirho.rs` is `GHC.Iface.Syntax`, with GHC's names, constructors and order of fields. The two macros in `codec_chirho.rs` declare each type once and give it its reading and writing, so the numbers beside the constructors are the whole format. The exporter's `EncodeTypeChirho.hs` and `EncodeSyntaxChirho.hs` have the same numbers.

Declarations are read one at a time because GHC reads them so, and because `GHC.Internal.Types`, which every program needs, is almost half the file: the unboxed sums of 2 to 63 alternatives.

## What is different from GHC's own interface files

| | |
|---|---|
| Added | The declarations GHC has built in (`Int`, `Bool`, lists, tuples, `~`, `Type`, the primitive types and operations), made by GHC's `tyThingToIfaceDecl`. A primitive type looks like a data type without constructors; its module, `GHC.Internal.Prim`, tells them apart. Primitive operations are plain ids; their table is `haskelujah-prim`'s. |
| Left out | Unfoldings, arity, strictness, rules, annotations, documentation. |
| Left out | 54,398 of 71,273 ids: workers, floated constants, instance method bodies, `Typeable` constants. An id stays when an export, a declaration or an instance mentions it, or when it is a default method (`$dm`), whose name GHC derives. |
| Derived, as in GHC | A newtype's coercion `N:T` has no declaration: it follows from the newtype. |

## Proof

`src/interfaces_chirho/tests_chirho.rs`: the reader decodes all of the file and writes the same bytes again; and it finds, for every package, as many modules, exports, constructors, methods, instances and so on as GHC counted in its own values, `ids_left_out` being only GHC's to know.
