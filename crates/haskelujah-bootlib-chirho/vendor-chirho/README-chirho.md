<!-- For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV) -->

# GHC 9.14.1's libraries, vendored

This directory holds the source of three of GHC's own libraries, unmodified, so that the compiler can build them with no GHC installation and no file of GHC's on disk. Nothing here is edited by hand. `../reference-chirho/vendor_chirho.py` writes every file, and `cargo test -p haskelujah-bootlib` fails when a byte differs from `SHA256SUMS-chirho`, or when a file is missing or added.

## What is here

| Path | What | From |
| --- | --- | --- |
| `ghc-9.14.1/libraries/ghc-internal/` | 384 files, 4,406,300 bytes | the source tarball |
| `ghc-9.14.1/libraries/base/` | 268 files, 827,866 bytes | the source tarball |
| `ghc-9.14.1/libraries/ghc-prim/` | 5 files, 30,562 bytes | the source tarball |
| `ghc-9.14.1/LICENSE` | GHC's licence | the source tarball |
| `ghc-9.14.1/rts/include/MachDeps.h`, `rts/Signals.h` | the two runtime headers the libraries' modules include | the source tarball |
| `ghc-9.14.1-aarch64-apple-darwin/` | five headers GHC's build generates for the target | an installed GHC |
| `SHA256SUMS-chirho` | the SHA-256 of each of the 665 files (5,315,717 bytes) | the script |

612 of the files (4,964,489 bytes) are embedded in the compiler: each library's `src/` and `include/`, its cabal file, build-info file and `LICENSE`, ghc-prim's `Dummy.hs`, GHC's `LICENSE`, the two runtime headers and the five generated headers. `../src/embedded_chirho.rs` lists them. The others (C sources, JavaScript sources, changelogs, autoconf inputs, the tools that generate the Unicode tables) are kept so that the libraries are whole, and are not read by the compiler yet.

## Where it comes from

- **The source tarball.** `https://downloads.haskell.org/ghc/9.14.1/ghc-9.14.1-src.tar.xz`, SHA-256 `2a83779c9af86554a3289f2787a38d6aa83d00d136aa9f920361dd693c101e77`. The script checks that hash before it reads anything.
- **The generated headers.** `ghcversion.h`, `ghcautoconf.h` and `ghcplatform.h` of the `rts` package, and `HsBaseConfig.h` and `EventConfig.h` of `ghc-internal`, hold what GHC's `configure` found out about the target: the sizes of C types, the values of error numbers and signals, which system calls exist. They are not in the tarball. They were copied from GHC 9.14.1 for `aarch64-apple-darwin` as Homebrew installs it (formula `ghc` 9.14.1, bottle `arm64_golden_gate`, SHA-256 `7d73833d6670f99dd90255042318d2d109d7a1a7b138cc825253ef7246b95451`), which `ghc --info` reports as built from Git commit `902339d332fb4ce2b3c87dcac1ee6495d41ad886`. Another target needs a directory of its own with these five files.

## What is left out

- `tests/` of each library: they are not part of what is built.
- `ghc-internal/gmp/`: the bundled sources of the GMP library. This compiler builds `ghc-internal` on its bignum backend written in Haskell.
- `ghc-internal/configure`: the shell script autoconf writes from `configure.ac`, which is here.

## Licences

GHC and these libraries are under the BSD-style licence in `ghc-9.14.1/LICENSE`; each library carries its own `LICENSE` file as well, with the further notices that apply to parts of it. All four files are embedded in the compiler beside the sources. The crate's licence expression is `(MIT OR Apache-2.0) AND BSD-3-Clause`: the first part for the crate's own code, the second for what is vendored.

## Writing it again, and checking it

```sh
python3 reference-chirho/vendor_chirho.py --tarball /path/to/ghc-9.14.1-src.tar.xz
python3 reference-chirho/vendor_chirho.py --tarball /path/to/ghc-9.14.1-src.tar.xz --check
```

Both run from the crate's directory and need GHC 9.14.1 for `aarch64-apple-darwin` on the path, for the generated headers. The first writes this tree, the list of hashes and the table of embedded files. The second writes nothing and fails when any of them differs.

## In git

`.gitattributes` marks every file here as bytes, so that no checkout changes a line ending. GHC's tree brings its own `.gitignore` files, and one of them names a file that is vendored: `ghc-9.14.1/libraries/ghc-internal/include/HsBaseConfig.h.in`. That file is in the repository because it was added with `git add -f`; the hash test fails in a checkout that lacks it.
