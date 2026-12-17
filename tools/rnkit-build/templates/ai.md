# __NAME__

- Start at __ENTRY__. __INTRO__ Place screen bodies in src/screens, shared controls in src/components and route declarations in src/router. Keep hosts limited to platform setup.
- Use rust_native::prelude and the native layout system. Preserve the user's host customizations.
- Read `rnkit context --json` for the selected targets and source paths. Check the version in Cargo.lock. Find current signatures with `rnkit api button --common --json`.
- Use `rnkit doctor --json` and `rnkit check --target <platform> --json` for affected hosts. Run `rnkit test --target <platform> --locked` once there is a Cargo.lock. Check real UI behavior separately.
- Report the platforms actually tested. Never edit generated build output or commit credentials.
