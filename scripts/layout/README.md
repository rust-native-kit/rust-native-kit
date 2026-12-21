# Measure a layout through the native host

For the complete reader with four tabs use `rnkit init reading --example list-tabs --targets macos,web`.
Run `cargo generate-lockfile` in the app directory, then
`rnkit test reading_positions --target macos --release --locked --json`.
The standalone checks below isolate individual layout operations.

Create a disposable app, then copy the screen and its Rust test into it.
The following commands run on a Mac with the required desktop permissions.

```sh
cargo build --locked -p rnkit
app="$(mktemp -d)/Layout App"
cli="$PWD/target/debug/rnkit"
"$cli" init "$app" --name measurebook --targets macos,ios,android,web,windows
cp scripts/layout/app.rs "$app/src/lib.rs"
cp scripts/layout/ui.rs "$app/tests/ui.rs"
cd "$app"
cargo generate-lockfile
"$cli" test note_layout --target macos --locked --json
```

Run the same scenario with the [tools for each host](../../docs/testing.md#run-on-a-host).
The 13 steps include 11 distances and two presses. Check the six sizes,
the two vertical gaps and the horizontal gap before expansion, after expansion
and after reset. The nominal horizontal distances are 12, 24 and 12.

AppKit's text accessibility frame on the tested Mac extends a point beyond
each alignment edge. Its measured horizontal gaps were 10, 22 and 10. The
sample declares a two-point tolerance on macOS and one unit elsewhere.
The smoke test also checks the change between measurements, so the expansion
must still add twelve units within one unit of device rounding.

To run the example and two negative tests from this checkout, run
`RNKIT_CHECK_UI=1 RNKIT_CHECK_LAYOUT=1 sh tools/rnkit/check-build.sh web`
with Playwright available, or replace `web` with the desired target.
An incorrect distance must report the observed gap and the step number.
A missing anchor must fail without inventing a distance.

## Check intermediate frames on iOS

Run `scripts/layout/transitions_ios.sh <booted-iphone-udid>` on macOS.
Keep the simulator available to this test until it prints
`RNKIT_TRANSITIONS_PASS`. It launches and removes its own UIKit test app.
The checks sample presentation layers during a keyboard dismissal, a
rapid page replacement and a resize. Also run the
[screen transition scenarios](../../docs/transition-testing.md) against
the app, because the test app does not cover the VM or system input methods.

## Review the rendering

With the same app, run the following from its root.

```sh
"$cli" test note_details --target macos --snapshots mac-light --locked --json
"$cli" test note_visuals --target macos --snapshots mac-light --locked --json
```

Choose a profile for the current device and appearance. `note_details` crops
the header and title. `note_visuals` records the window before and after
expansion. See [the image review workflow](../../docs/testing.md#compare-rendered-pixels)
for selecting a reference. A new profile intentionally fails its first run.

To check the comparison itself, enable `RNKIT_CHECK_SNAPSHOTS=1` alongside
`RNKIT_CHECK_UI=1 RNKIT_CHECK_LAYOUT=1` in the smoke test above. The script uses a
temporary profile in a disposable app, checks a repeat match and changes the
title to confirm that only its image fails. It removes its temporary
references before the next check.

## Inspect text inside a frame

Copy [alignment.rs](alignment.rs) to the sample's `src/lib.rs` and
[alignment_ui.rs](alignment_ui.rs) to `tests/ui.rs`. Run
`rnkit test label_positions --target macos --snapshots mac-light --locked --json`
in the app directory. Choose a corresponding target and profile for each
host. The 13 steps record eight crops, including a single line and two
Korean lines at the top, middle and bottom. Review each image at the
original device scale. The label's requested frame should stay the same as
the text moves. Native shaping, font metrics and DPI rounding can differ.

On macOS, compare the rendered baselines of a one-line field and a wrapping
field with the same short string. Run these commands from the repository root.

```sh
swiftc platforms/apple/rnkit-swift/src/Typography.swift scripts/layout/label_metrics.swift -o /tmp/rnkit-type
/tmp/rnkit-type
```

The check exercises intrinsic and fixed heights, clipping and tail truncation,
and font sizes from 11 to 34 points. A difference of more than one physical
pixel at either edge of the text fails the check.

## Resize a Mac window containing long text

Run `cargo run --locked -p counter --example appkit_check -- --only wrapping`
on macOS. The test resizes a window from 360 to 960 points and back. It
checks that the page and its button use the same width and that wrapping
returns to the original height. It also includes a single-line label with
an ellipsis.

## Fill and fixed bounds

In a fresh disposable project prepared above, copy `fill.rs` to `src/lib.rs`
and `fill_ui.rs` to `tests/ui.rs`. Run
`rnkit test fill_bounds --target macos --locked --json` or select another host.
The schedule checks that a fixed heading and an overlay keep their content
height above a growing group with two spacers. The date follows the
heading directly. The 20-point empty label has 64 points of space on
either side, including after a padding change.

The 26 steps check a screen-filling overlay, a component whose fixed width
is overridden, a child with different leading and trailing insets, and two
siblings with spare horizontal space. The last child stays 80 units wide.
Changing its parent's outer padding reduces the heading width by 20 and
resetting restores it. AppKit includes the alignment edges in its text
accessibility frame. The relative change still has to be 20.

## Update insets while the screen stays open

Copy [insets.rs](insets.rs) to the app's `src/lib.rs` and
[insets_ui.rs](insets_ui.rs) to `tests/ui.rs`. Run
`rnkit test content_insets --target macos --locked --json` or select another target.
A single state value changes a bordered overlay, individually inset layers,
and both axes of a weighted row. The 39 steps include 36 measurements.
Reset must reproduce the first nine, including the spacing between layers.

## Keep the end of a conversation visible on a phone

Run `python3 scripts/layout/prepare.py /tmp/reading --screen scroll_end --targets ios,android`
with an unused app directory. Inside it, run `rnkit test scroll_end --target ios --locked`
or select Android. [The screen](scroll_end.rs) changes the height available
to a mounted vertical scroll view. [The test](scroll_end_ui.rs) checks the
initial position, the last row after two height changes and a return to
the first row. It drives layout directly so a connected hardware keyboard
can stay enabled.

## Resize a virtual list

Copy [viewport.rs](viewport.rs) to the app's `src/lib.rs` and
[viewport_ui.rs](viewport_ui.rs) to `tests/ui.rs`, then run
`rnkit test list_viewport --target macos --locked --json` or select another target.
The layout smoke test above includes this scenario.

A column shares its remaining height with a list of 100,000 interactive
rows. The list starts with a one-unit minimum in both directions. The
test measures its allocated size and taps a row beyond the initial
render range. It changes the padding, scrolls to the end, grows again
and appends a row. All 19 steps use the same mounted list. Individual
row widths allow for a native scrollbar. The smoke test also checks
that the width changes by 48 logical units in both directions.

## Edit rows in place

Create the four-tab reader with
`rnkit init reading --example list-tabs --targets macos`. From the generated
project, create a lockfile with `cargo generate-lockfile` and run the
scenarios separately. Each one starts from a fresh instance.

| Screen | Command |
| --- | --- |
| [Edit](../../tools/rnkit-build/templates/list-tabs/src/screens/edits.rs) | `rnkit test list_edits --target macos --locked --json` |
| [Fix](../../tools/rnkit-build/templates/list-tabs/src/screens/offset.rs) | `rnkit test list_offset --target macos --locked --json` |

The 45-step scenario visits the middle of a 100,000-row list. One tap
inserts two batches around the first visible key and resizes another row.
Reordering, deleting and clearing then exercise the list's existing handles.
The per-button counter lives in its cell. It survives visible moves and
starts over when the same key is inserted after clearing. Keys have the high
bit set so signed conversions at a native boundary are observable.

The Fix test selects its tab before running 14 steps with key anchoring off. The distance from the header
to row 50000 must change by the actual height above it. This catches a host
that locks to the same index or the same key across a change in height.

## Scroll on both axes

In the same project, run `rnkit test scroll_axes --target macos --locked --json`
or select another host. The test opens the [Pan tab](../../tools/rnkit-build/templates/list-tabs/src/screens/scroll.rs).
Separate vertical and horizontal viewports report
their current edge through Rust state. The 14 steps verify that moving one
viewport leaves the other in place. The content exceeds its viewport by
less than one gesture in this fixture.

## Fill the active page after a resize

Use [pages.rs](pages.rs) and [pages_ui.rs](pages_ui.rs) as the screen
and test. Run `rnkit test bounded_pages --target macos --locked --json`.
A column allocates the remaining height to a tab container. A 40-unit
title and an area with 56 units reserved below it fill each page.
After opening a detail, shrink the available space on every edge, visit
another tab and restore the original size. The 48 steps check all seven
layouts, including the detail and previous page restored from history.

## Switch between retained pages

Create a new app with all four screens. The preview SDK also includes
the script and screen sources. Use its bin/rnkit and run these commands
from the SDK directory when working outside the source checkout.

```sh
cli="$PWD/target/debug/rnkit"
app="$(mktemp -d)/Reading App"
python3 scripts/layout/prepare.py "$app" --cli "$cli"
cd "$app"
"$cli" test reading_positions --target macos --locked --release --json
"$cli" test swapping --target macos --locked --release --json
"$cli" test list_edits --target macos --locked --release --json
"$cli" test list_offset --target macos --locked --release --json
"$cli" test scroll_axes --target macos --locked --release --json
```

Use `--screen pages` or `--screen insets` to generate one of the layout
checks above. Use `--screen edits`, `--screen offset` or `--screen scroll`
for a single list or scroll test.

Use `--targets web` with the Python script to generate only the web host,
or choose any subset of the five targets. For Android use a compatible
signed app or add [the test key flag](../../docs/testing.md) on a dedicated
emulator. Select a simulator or emulator with `--device`.

* `reading_positions` runs the edits, fixed offset and two-axis checks in
  one process. It then scrolls a six-row list by one row, switches between
  tabs and verifies scroll positions, selections and the counter in a
  retained cell. A hidden page with a duplicate label must be unreachable.
  The 95 steps include 27 distance checks.
* `swapping` moves between two pages 32 times and presses the same
  visible cell after each return. It checks for a reset counter, a stale
  selection or an extra accessible page. It has 194 steps.

The web smoke test also runs [check-edits.cjs](check-edits.cjs) on the
standalone edit screen. It checks element identity, keyboard focus and
the order and size of the accessible list after moving a row in each
direction. It runs again with the atomic DOM move disabled.

Use [bounds.rs](bounds.rs) and [bounds_ui.rs](bounds_ui.rs) as the app
and its UI test to exercise `rnkit test bounds --target web --json`.
The 120 by 80 rectangle follows a 3 to 2 ratio. A button below an inert
gradient must still activate. On iOS and Android the scenario uses an actual
coordinate tap. The top design scales from its 300 by 200 coordinate space
to a maximum of 240 by 160.
