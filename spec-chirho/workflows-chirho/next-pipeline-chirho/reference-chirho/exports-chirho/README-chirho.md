<!-- For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV) -->

# Installed library exports

Use this reference to compare a source-derived export list at the renamed level. It is never an input to resolution, evidence search or code generation. A missing module is unmeasured. A present module with zero exports has a measured empty interface.

```mermaid
flowchart TD
    db_chirho[GHC 9.14.1 global package database] --> list_chirho[Enumerate exposed and hidden modules]
    list_chirho --> provider_chirho[Follow package aliases to an exact provider]
    provider_chirho --> api_chirho[Load the interface with GHC including wired Prim]
    api_chirho --> avail_chirho[Enumerate mi_exports and AvailTC memberships]
    avail_chirho --> tsv_chirho[Emit each module and its sorted exports]
    tsv_chirho --> compare_chirho[Compare to the saved TSV byte for byte]
    source_chirho[Renamed declarations from library source] --> check_chirho[Compare by module and original identity]
    tsv_chirho --> check_chirho
```

Run `python3 -I -B check_exports_chirho.py` in this directory on aarch64-apple-darwin with GHC 9.14.1. It remeasures the installed packages in private temporary storage. The global package database supplies the exact units. A different build of GHC may use other unit IDs. Investigate a difference before changing the target or the reference. The comparison never rewrites the reference.

The UTF-8 TSV is generated data. Each row begins with one of these tags. Fields contain no tabs, CR or LF.

| Tag | Fields following the tag |
| --- | --- |
| P | Package, versioned package ID, GHC unit string, module count |
| M | Surface package, surface module, exposed or hidden, provider unit, provider module, export count |
| E | Defining unit, module, namespace, occurrence, then optionally the same four fields for the parent |

Keep the surface and provider distinct. For example, package `ghc-prim` re-exports `GHC.Prim` from `GHC.Internal.Prim`. Resolve unit strings through P records. Do not truncate hashes or guess package names by splitting on a hyphen. Namespace is `type`, `value`, `data` or `field:<constructor>`. The field constructor distinguishes field namespaces. It is independent of a record selector's type parent.

Only explicit E rows enter the export set. GHC's `AvailTC` may name a parent missing from that set. The installed libraries contain 57 such membership edges. Three distinct child and parent pairs even come from different defining modules. Preserve standalone names and the real parent membership of bundled pattern synonyms. In Python, `read_exports_chirho(bytes_chirho)` returns the unit map and modules indexed by the pair of surface package and module. Each module's `exports_chirho` maps the original four-tuple to a parent four-tuple or None.

## Measured on 2026-12-14

The three packages contain 268 ghc-internal, 14 ghc-prim and 241 base module entries. Of the 523 entries, 13 are package aliases and eight are empty. Together they expose 26,326 export occurrences with 4,531 parent edges and 838 fields. All 1,566 names and namespaces of GHC.Internal.Prim matched the separate primitive API measurement. Package visibility and module availability do not measure the reach of the source parser or type checker.

A second extraction reproduced the file exactly. The structural reader rejected truncation, an unknown namespace, a wrong parent namespace and an altered package alias. A well-formed name change in GHC.Internal.Base passed structural validation and failed against a fresh GHC measurement. Structural checks alone cannot vouch for identity.
