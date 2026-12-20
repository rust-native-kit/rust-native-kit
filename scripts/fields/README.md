# Exercise native text input from one Rust scenario

From this checkout, choose a new directory outside your app and select one
or more installed targets. For example, on a Mac with Xcode and a simulator
already running, use the following commands.

```sh
cargo build --locked -p rnkit
app="$(mktemp -d)/Daily Notes"
cli="$PWD/target/debug/rnkit"
"$cli" init "$app" --name fieldbook --targets macos,ios,android,web,windows
cp scripts/fields/app.rs "$app/src/lib.rs"
cp scripts/fields/ui.rs "$app/tests/ui.rs"
cd "$app"
cargo generate-lockfile
"$cli" test edit_entry --target macos --locked --json
"$cli" test edit_entry --target ios --locked --json
"$cli" test editor_focus --target ios --locked --json
"$cli" test submit_entry --target macos --locked --json
```

Choose a device explicitly when several are available. Use the appropriate
[host requirements](../../docs/testing.md#run-on-a-host) for each target.

The 23 steps in `edit_entry` cover two native editors with stable IDs. They verify Korean
input, replacement, keyboard focus, two lines, clearing and a save that
changes the title, count and button state. The state-derived labels also
detect a driver that updates only the native control.

`editor_focus` moves focus from the title to the body and checks both
editors. On iOS and Android it also taps Save once, checks the saved value
and verifies that both editors have lost focus. The Chromium checks in
`check-submit.cjs` exercise background taps and clicks with touch and mouse.

The separate `submit_entry` test fills and submits the title twice, checks the
accepted text and number of deliveries, and ensures clearing the field
disables Save. It uses the native Return action and needs Android API 30
or later for the automation step. The browser check also simulates
composition around Return and repeated keydown events. Exercise real IME
candidate selection separately on devices.

To verify the failure cases, run the following in the SDK checkout with the
desired platform, using a disposable test device.

```sh
RNKIT_CHECK_UI=1 RNKIT_CHECK_FIELDS=1 sh tools/rnkit/check-build.sh macos
```

This runs the reader scenario and the note scenario. It also expects a
wrong value, a focus check on the wrong control and a lost-focus check on
a missing editor to fail. Two fields with the same ID must produce an
ambiguity error before the first edit.
