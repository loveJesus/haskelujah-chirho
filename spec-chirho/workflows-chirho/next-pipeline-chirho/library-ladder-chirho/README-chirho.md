<!-- For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV) -->

# Next: the library ladder

Every Haskell program stands on three libraries that come with GHC: `ghc-internal`, `ghc-prim` and `base`. A compiler that replaces GHC has to compile them itself. The library ladder is the one command that says how far the Next pipeline gets with each of their declarations today, and what stops each one that does not get to the top.

GHC 9.14.1 accepts every line of these libraries. A declaration that stops short here is therefore a gap in this compiler and never a fault in the source. The refusal that holds back the most declarations is the next piece of work.

## Running it

```sh
haskelujah library-ladder-chirho                         # the totals
haskelujah library-ladder-chirho <directory>             # also writes the two kept files there
haskelujah library-ladder-chirho <directory> <rows.tsv>  # also writes one line per declaration, placed by the file and line its line markers give
```

It needs no GHC and reads no file: the libraries are inside the compiler (see [the boot libraries](../sources-chirho/boot-libraries-chirho.md)). A run takes about a second.

Two files are kept in this directory and are always what the command writes now. The test `the_kept_measurement_is_current_chirho` fails when they are not, and names the command that refreshes them. A change that moves a declaration therefore shows up as a difference in these files in the same commit.

| File | What it holds |
| --- | --- |
| `summary-chirho.txt` | Declarations at each level, for the three packages together and for each, and the refusals ranked by how many declarations each holds back. |
| `modules-chirho.tsv` | One line for each source: package, module, its declarations, and how many are at each level. `Module[boot]` is the module's `.hs-boot` file. |

The table of every declaration is about 4.6 MB and is written only when asked for.

## The levels

| Level | What it says about a declaration |
| --- | --- |
| `unread` | The compiler has not read it. Its source is not ready for the parser, or the reader refuses something inside it. |
| `parsed` | The parser built all of it with no recovery and joined it with no neighbour, and the syntax tree keeps it. |
| `renamed` | Every name in it resolves. |
| `typed` | Its signature or head is checked. |
| `coded` | Its body is checked and lowered. |

Each level needs the one before it. A declaration that is not at the top carries the reason: either the compiler refuses something in that declaration, or the declaration waits for refusals elsewhere. Name resolution takes a module whole today, so one unread declaration keeps the rest of its module at `parsed`, waiting.

`parsed` says what this compiler did, not that it read the declaration as GHC reads it. The parser accepts some text that GHC refuses, and nothing at this level compares the two readings. The first comparison is at `renamed`, against the names GHC itself exports from each module ([reference-chirho/exports-chirho](../reference-chirho/exports-chirho/README-chirho.md)).

## How a run goes

```mermaid
flowchart TD
  plan["Plan each package for the target<br/>sources_chirho"] --> ready["Make each source ready:<br/>hsc2hs in typing mode, the C preprocessor, the header's flags"]
  ready -->|not ready| refused["One unread row for the source,<br/>with the reason"]
  ready --> read["Read the text and collect every refusal with its place<br/>read_source_chirho"]
  plan -->|GHC.Internal.Prim has no source| prim["One row for each primitive,<br/>typed when the checker builds its type<br/>primitives_chirho"]
  read -->|the reading ended| refused
  read --> items["Tell declarations apart by the layout rule<br/>items_chirho"]
  items --> rows["One row per declaration; a signature and its clauses are one row<br/>built_rows_chirho"]
  rows --> rename["Resolve names, a module at a time<br/>rename_chirho"]
  rename --> cap["A source hsc2hs wrote in typing mode<br/>stops at typed<br/>cap_typing_mode_chirho"]
  cap --> report["Totals, counts per module, the table<br/>report_chirho"]
  refused --> report
  prim --> report
```

## What a row is

A row is a declaration as Haskell's layout rule tells declarations apart, not as the parser does. A declaration runs from one token that starts a line at the column of the module's body to the next such token. Braces hold their lines together. The header runs from `module` to its `where`. The parser is not asked, because when it gives up on a declaration it can leave it in pieces, some of them whole-looking, and a piece is not a declaration.

A signature and the clauses it is for are one row. A pragma that starts a line at the margin stands between declarations; any other pragma belongs to the declaration it follows.

A declaration is `parsed` only when none of these holds:

| Refusal | What happened |
| --- | --- |
| A refusal of the reader inside its bytes | A recovery of the parser, a pragma the compiler does not check, an import it has no unit for, and the like. Each is the reader's own message, with the token the parser stopped at in brackets. |
| "the parser read this declaration and a neighbour as one" | A node of the parser covers tokens of more than one declaration. |
| "the parser left a part of this declaration outside every declaration" | A token of it stands in no node. |
| "the syntax tree keeps nothing of this declaration" | The parser built it and the tree handed to name resolution has no declaration there. |

A refusal that stands between declarations, as a top-level pragma does, is a row of its own, and the declarations around it are read. A refusal with no place in the text is every row's. When the reading ends before there is a tree, the source is one unread row.

The strict reading that `haskelujah check` and `run` use is the same code: it returns the first refusal of the reading that the ladder collects in full.

## What is held back on purpose

- A primitive of `GHC.Internal.Prim` is a name with no source. It is `typed` when the checker builds its type ([the primitive interfaces](../sources-chirho/primitive-interfaces-chirho.md)), in one bounded arena shared by all of them, and `renamed` with the checker's reason otherwise. None is credited with code.
- A `.hsc` source is read through hsc2hs in typing mode, where every value computed in C is a placeholder of the right type and the wrong value. None of its declarations goes beyond `typed`.
- Only `ghc-internal` has a unit in name resolution today. The declarations of the other packages wait at `parsed`.

## Where the code is

| Part | Place |
| --- | --- |
| The command | `crates/haskelujah-cli-chirho/src/next_chirho.rs`, `ladder_chirho` |
| Levels, rows, the run | `crates/haskelujah-next-chirho/src/ladder_chirho.rs`, `climb_chirho` |
| Sources made ready | `ladder_chirho/sources_chirho.rs` |
| Rows of one source | `ladder_chirho/syntax_chirho.rs` |
| Name resolution, the typing-mode cap | `ladder_chirho/rename_chirho.rs` |
| The primitives | `ladder_chirho/primitives_chirho.rs` |
| The three texts | `ladder_chirho/report_chirho.rs` |
| The reader that collects refusals | `crates/haskelujah-next-chirho/src/next_chirho/parse_chirho.rs`, `read_source_chirho` |
