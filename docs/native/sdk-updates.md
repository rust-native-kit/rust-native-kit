# Check an SDK update

Compare the bindings with a newer platform SDK.

Generate a candidate inventory in a separate directory. Compare matching main API tables using the same target and scope.

```sh
cargo run --locked -p rnkit-codegen -- changes "$PREVIOUS_API_TSV" "$CANDIDATE_API_TSV" --check > changes.tsv
```

This works with the Android platform and library tables, Apple Clang inventories, Windows App SDK table and the two main Web tables. The report uses the owner, kind and declaration key to compare rows. It records additions, changed Rust names or features, missing paths, version changes and newly unreadable headers. A missing row means the new run did not observe it. Only explicit removal metadata establishes an upper version bound. A change to both the Rust path and feature for a single method produces two entries.

With `--check`, any row marked `review=true` causes a nonzero exit after the report is written. Omit the flag to inspect all changes without enforcing the review step. Newly bound rows and deprecation notices alone do not fail the check. Invalid inputs, duplicate declarations and incompatible table formats are errors either way. Use the separate Apple signature, Swift symbol and Web overload inventories to review details that the main tables cannot express. This command runs during SDK maintenance and has no application runtime dependency.
