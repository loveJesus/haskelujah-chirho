<!-- For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV) -->

# Extract the Next compiler and shared STG lowerer Chirho

The revised GHC replacement plan resumes on `next-pipeline-chirho` from the held unit 764 candidate `eb09afc3`. The existing unit 764 worktree and its receipts stay available. Its Rust check passed. Its runtime test build timed out with zero results.

- [x] Create the retained development branch from the saved candidate in an isolated worktree.
- [x] Put Core-to-STG lowering in `haskelujah-stg-lower`, used by both pipelines.
- [x] Put the Next pipeline in `haskelujah-next`. Route the CLI to it and retain the public driver paths as re-exports.
- [x] Move six native backend refusal tests to the driver suite.
- [x] Check the selected dependency tree. Next and the STG lowerer both exclude the driver and native backends.
- [ ] Run the lean and native refusal suites, lint the new crates, check the CLI and record build timing with cache state.
- [ ] Commit the owned changes, scan the outgoing range and publish through a verified credential path.

Dependency direction: CLI → Next → shared STG, HIR, TC and runtime. The legacy driver depends on Next for API compatibility. Next's normal and test builds do not depend on the legacy driver or its native backends. Source library semantics and default pipeline selection are outside this extraction.

One sequential validation window requested through Metropoliluya DM 6490. The previous unit 764 test window remains historical. The newly extracted packages have their own worktree target. An initial build there will be recorded separately from a warm rebuild.
