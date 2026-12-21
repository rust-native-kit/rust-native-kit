# Test a generated app

Choose the check that answers your question. For interactive changes use the
[screen transition checks](transition-testing.md) to exercise keyboards, rapid
input, cancellation, resizing and restoration during the change.

| Command | What passes |
| --- | --- |
| `rnkit test --locked` | Cargo tests in the app workspace, including headless tests |
| `rnkit test --target web --locked` | The Cargo tests and a host build |
| `rnkit test open_details --target web --locked` | One named UI scenario observed on the running site |

For a new project, run `cargo generate-lockfile` before the first locked command.
Run both the workspace tests and the relevant scenarios in CI. A named scenario
does not run the other tests. `--filter` selects ordinary Rust tests.

## Write a scenario

The default starter includes [open_details](../tools/rnkit-build/templates/app/tests/ui.rs).
It checks the Home button, opens Details, checks the back button, goes back
and checks Home again. A selector such as `app.button("Go back")` records
nothing on its own. Call `.expect_enabled()` to check that the button is ready.

Put additional scenarios in `tests/ui.rs`. The starter imports `App` and
includes `rnkit-test` as a development dependency. This example uses the
[page counter](../tools/rnkit-build/templates/tests/ui.rs) in the Reader
example.

```rust
use rnkit_test::ui::App;

#[rnkit_test::ui]
fn first_page(app: &App) {
    app.expect_text("1 / 12");
    app.button("Previous page").expect_disabled();
    app.button("Next page").press();
    app.expect_text("2 / 12");
    app.button("Previous page").expect_enabled();
}
```

The macro records a sequence in an ignored Cargo test. The CLI selects it by
exact name, builds the host and gives a separate driver the recorded steps.
Use plain Rust loops and functions to describe a sequence. Assertions and
presses happen during playback. A sleep during recording only slows down
recording. Use expectations to wait for the result of each action. A scenario
takes 1–1024 steps and needs at least one expectation.

Each step resolves the element again. Use a unique piece of plain, displayed
text in `expect_text`. Use the button's accessible name for `button`. When two
buttons share a name, assign a stable ID in the app with `.test_id("reader.next")`
and match **both** values in the test.

```rust
app.button("Change page").test_id("reader.next").press();
```

A matching button must be enabled before a press. The driver stops on
ambiguous matches or an uncertain press. It never chooses the first match
or retries a potentially delivered press. Keep selectors free of private
data. For additional layout assertions, see the
[Reader checks](../scripts/reader/README.md).

## Exercise physical mobile input

```rust
use rnkit_test::ui::{App, Orientation};

#[rnkit_test::ui]
fn login_rotation(app: &App) {
    app.rotate(Orientation::Portrait);
    app.button("Sign in").tap();
    let field = app.field("name");
    field.fill("Sample");
    app.rotate(Orientation::LandscapeLeft);
    field.expect_value("Sample");
    field.expect_focused();
    app.element("name").expect_above_keyboard();
    app.element("continue").expect_above_keyboard();
}
```

Run a named scenario with `rnkit test login_rotation --target ios --json`
or `--target android`. Enable a docked software keyboard on the test device.
Dismiss first-run prompts such as Gboard's handwriting tutorial before the
run. A floating keyboard or tutorial can cover the controls under test.
A mobile `.tap()` targets the button center using a touch sequence. Assert
the resulting state because successful injection alone cannot establish
which view received the touch. Android `.press()` uses an accessibility
action. The inspector command `rnkit press` dispatches an event. The JSON
report lists the activation method for each planned press or tap. The
mobile drivers restore the original orientation after a normal test exit.
During an Android drawer transition, button actions wait until the
destination is accessible. Content behind an open drawer stays hidden
from button queries while the dismiss button remains available.

If `rnkit press` or `rnkit type` reports that the input was confirmed but the
updated screen could not be read, use `rnkit look` to check the result.
The app already received the input. If the command timed out before
confirmation, check the screen before deciding whether to retry.

## Check size and spacing

Name a visible element with `.test_id("note.title")`. Resolve the same ID
again after an interaction, even when the original element has been replaced.

```rust
let title = app.element("note.title");
title.expect_size(96, 36);
title.expect_right_of("note.cover", 12);
app.button("Expand").press();
title.expect_right_of("note.cover", 24);
title.expect_below("note.header", 10);
```

Each dimension is one assertion. A horizontal gap uses the target's left edge
minus the other element's right edge. A vertical gap uses the target's top
minus the other's bottom. Both use physical directions in any writing system.
Give the two elements distinct IDs. An ID must resolve exactly once.

These checks use the bounds that a native accessibility client or browser
can observe. Apple reports points, Android converts screen pixels to dp,
Windows converts UI Automation rectangles to effective pixels at the window
DPI, and the browser reads CSS pixels. Clipping, transforms and the operating
system's accessibility margins can affect the result. A decorative view can
be absent from the accessibility tree. Choose a visible control for the test.

The default tolerance is one logical unit per measurement.
`title.within(0).expect_width(96)` requests an exact width for that assertion.
The [layout example](../scripts/layout/README.md) uses `app.target()` to set
an explicit allowance for the AppKit accessibility frame. The test executable
runs on the build host. Its own `cfg(target_os)` can differ from the app.

The JSON report lists each measured step under `ui.measurements`, including
the expected distance, actual distance and tolerance. A persistent mismatch
returns `LAYOUT` with the last value. A missing element returns `MISSING`.
The runner checks the measurements independently before accepting a pass.

## Compare measurements across hosts

Keep the JSON from a named scenario on each host. The comparison runs
locally without a manifest, a device or another build. You can compare
two devices on one platform or set a limit for the whole matrix.

```sh
rnkit test note_layout --target macos --locked --json > mac.json
rnkit test note_layout --target web --locked --json > web.json
rnkit compare-layout mac.json web.json --max-spread 2
```

For a release check, collect reports from the **same revision** and
include at least one from each target. Use consistent names for the files
when transferring them from the other build machines.

```sh
rnkit compare-layout phone.json pad.json android.json mac.json windows.json web.json \
    --require-all --max-spread 2 --json > comparison.json
```

* Each input must be a passing schema 1 report with measurements. The
  scenario name, step count, release setting, measured step numbers,
  measurement kinds and expected values must match. The tool checks
  each result against its original tolerance. Native tolerances can differ.
  The report does not identify the source revision or the test selectors.
* For each step, the spread is the largest observed value minus the smallest
  in logical units. `--max-spread` is an additional inclusive limit.
  For example, 6 and 10 both satisfy an expectation of 8 ± 2. Their spread
  is 4. A limit of 2 rejects that pair. Omitting the limit gives a summary.
* `--require-all` checks for iOS, Android, macOS, Windows and web. It accepts
  multiple reports for the same target. The input order determines the
  order of the values in every `actual` array. The comparison omits paths,
  device identifiers and text values. It accepts 2–64 files up to 4 MiB each.
* A spread above the limit exits with failure and code `LAYOUT_SPREAD`.
  Incomplete or incompatible inputs give `LAYOUT_REPORT`. The command never
  sends reports to a server.

These values describe accessibility frames or DOM bounds. A system control
can draw inside those bounds. Review screenshots separately for clipping,
colour and glyph shapes.

For example, run the macOS alignment check from a source checkout.

```sh
cargo run --locked -p counter-native --example appkit_layout
```

It uses the same page and inset fixtures as the UI tests. It reads the
native alignment rectangle with `alignmentRectForFrame:` and prints both
the view frame and the accessibility frame. In one run a 284 × 40 label
had a 284 × 40 alignment rectangle, a 288 × 40 view frame and a 286 × 42
accessibility frame. Adjacent labels with a layout gap of zero reported
an accessibility gap of −2. Android also rounds logical positions to
hardware pixels. On the page and inset fixtures the largest cross-host
spreads were 2.38 and 2.19 respectively. Both still fail a spread limit
of 2. Inspect the affected control and the individual measurements before
changing a tolerance.

The alignment probe follows the same buttons in the same order, including
restoring full width while the second tab is selected. It skips hidden pages
when locating labels and reports each accessibility gap alongside the
alignment gap. In a separate cross-check of all 71 distances and dimensions,
the accessibility values from the probe matched the AppKit driver. Using
AppKit alignment rectangles alongside the other drivers' values for that
diagnostic gave a maximum spread of 0.381 logical units. The original
accessibility reports keep their original results.

## Scroll an identified viewport

Give the scroll container a stable ID with `.test_id("page")`. Request a
single movement, then observe an application change. The direction describes
the content you want to reveal. A downward scroll uses an upward finger
gesture on iOS.

```rust
let page = app.element("page");
page.scroll_down();
app.expect_text("Bottom");
page.scroll_up();
app.expect_text("Top");
```

Use `scroll_right()` and `scroll_left()` for a horizontal viewport. The driver
resolves the ID again for each action. UIKit uses a swipe, Android uses the
directional accessibility action, Windows uses the UI Automation scroll
pattern, AppKit uses its scroller's page buttons and a browser scrolls by
the client width or height. A control with no supported scrolling interface
can return `UNSUPPORTED`. On macOS keep the native scroller enabled.

The distance and inertia depend on the host. A successful request can
leave a viewport at an edge. Check a visible result such as an indicator
updated by `.on_scroll(...)` or the distance between two elements. A
scenario consisting only of scroll requests is invalid. See the
[scrolling fixture](../scripts/layout/README.md#scroll-on-both-axes).

## Edit a note

Match a text field or a text area with the ID from `.test_id("note.title")`.
The ID is independent of the current value and the placeholder.

```rust
use rnkit_test::ui::App;

#[rnkit_test::ui]
fn title(app: &App) {
    let title = app.field("note.title");
    title.fill("봄 12");
    title.expect_value("봄 12");
    title.expect_focused();
    app.expect_text("Title · 4");
    title.clear();
    app.expect_text("Title · 0");
}
```

`fill` focuses the control and replaces its contents. `clear()` is shorthand
for `fill("")`. Observe the resulting field value or a separate UI change,
especially if the app can reject edits. `expect_focused()` observes keyboard
focus without requesting it. Use `expect_unfocused()` after a focus transfer
or background tap. It requires the editor to still exist and have no keyboard
focus. Neither assertion checks whether the software keyboard is visible.
Each step looks up the editor again. Inputs
accept up to 4,096 UTF-8 bytes. Use `\n` for line breaks in a text area.
Other control characters are rejected at recording time.

Use `field.submit()` to send the native return action once to a focused
field. Follow it with an expectation on application state. In the example
above, add a submit handler to the title field before recording the test.

```rust
let title = app.field("note.title");
title.fill("spring");
title.expect_focused();
title.submit();
app.expect_text("Sent 1 · spring");
```

Browser tests press Enter on the selected input. AppKit targets only the
launched process. Windows targets the focused native child of the new
window and checks its process and thread. XCTest types a return into
the focused control. Android uses the accessibility IME action on API 30
and above. An unavailable action reports `UNSUPPORTED`. Keep hardware
keyboards and IME candidate selection in the device test plan.

The [note fixture](../scripts/fields/README.md) checks both kinds of editor
and the bound Rust state. Drivers use AppKit accessibility text replacement,
XCTest select-all and typing, Android accessibility actions, the Windows
UI Automation value pattern or Playwright. This tests committed changes.
Exercise IME composition, physical keyboards and candidate selection
separately on the relevant platform.

* XCTest can expose the same value for an empty field and for a literal
  copy of its placeholder. When these are indistinguishable, a direct
  assertion of either value returns `UNSUPPORTED`. Check a bound counter
  or a dependent button instead. The external XCTest runner probes the
  optional `hasKeyboardFocus` predicate at runtime. Its absence also
  yields `UNSUPPORTED`. The application contains no XCTest queries.
* Android builds a temporary test-only instrumentation APK with the host
  Gradle toolchain. For scenarios without images it instruments its own
  package and observes the app
  via [UiAutomation](https://developer.android.com/reference/android/app/UiAutomation).
  The CLI uses a fresh package name, refuses to replace an existing runner
  and attempts removal after each test, including driver failures.
  The runner holds the scenario as a private test asset. Use synthetic inputs
  on test devices. The app APK carries neither the runner nor the scenario.

## Run on a host

Use the CLI on a machine that can build the selected target. Run against a
dedicated app ID and test data. A mobile run installs over the app with that
ID and can retain its local data. Desktop tests launch a new instance. A
browser run gets a fresh context and a temporary loopback site. The CLI
controls the ordinary built application through the following interfaces.

| Target | Driver | Additional setup |
| --- | --- | --- |
| macOS | Accessibility API | Interactive Mac desktop, Xcode tools and Accessibility permission for the invoking process |
| Windows | UI Automation | Interactive desktop of the current user and the .NET 8 SDK. A session-zero or non-interactive runner reports `INTERACTIVE_DESKTOP_REQUIRED` before launching the app. |
| iOS | XCUITest | Xcode, one booted iPhone or iPad simulator or an explicit `--device` |
| Android | UiAutomation in a separate test APK | Unlocked emulator or authorized device. The APK must be installable. Use a debug build, your signed release or a [temporary release copy](#test-an-android-release-apk). |
| Web | Playwright | Node.js, the `playwright` package visible from the app and the selected browser binaries |

```sh
rnkit test open_details --target macos --locked
rnkit test open_details --target windows --locked --release
rnkit devices --target ios
rnkit test open_details --target ios --device "iPhone 17 Pro" --locked
rnkit devices --target android
rnkit test open_details --target android --device emulator-5554 --locked
npm install --save-dev playwright
npx playwright install chromium webkit firefox
rnkit test open_details --target web --browser chromium --release --locked --json
```

Desktop and mobile runs need uninterrupted access to the selected desktop or
device. Run one test at a time per device. Chromium is the default browser.
`--browser webkit` and `--browser firefox` select the corresponding Playwright
engines. `--release` applies to the test plan and the app build. Test commands
stay outside the deployed app.

### Restore a session across launches

Use a test account and an isolated backend. Open a second scenario with
the same package ID, endpoint, profile, features and signing identity.
Assert that it opens the expected account and content before interacting
with it. Also try launching offline. A change of backend may deliberately
select a different on-device database.

On macOS an ad hoc signature can change between `rnkit dev` and
`rnkit test`. A host waiting for a Keychain prompt can remain on its
launch screen and the first UI expectation may time out. Check for a
system prompt and see [development signing](./native/apple.md#development-signing).
Use the same development identity for both commands when testing across
native rebuilds. Preserve the database and its existing key.

On iOS a text field can appear in the accessibility tree during a sheet
transition. For a form that requests focus on appearance, wait for
`field.expect_focused()` before filling it and check the value before
submitting. Verify the resulting screen as well.

## Test an Android release APK

For a named scenario, `--android-test-key` makes a temporary copy of the
release APK. The independent runner uses its Android debug key and verifies
the copy with [apksigner](https://developer.android.com/tools/apksigner)
before installation. The staged APK and your host's signing configuration
are unchanged. The result includes `ui.androidTestKey = true`. The runner
and temporary files are removed after the test. The installed app remains
on the selected device. Use a dedicated test device with a compatible
signing identity. A conflicting install fails without removing app data.

```sh
rnkit test open_details --target android --release --android-test-key \
    --locked --device emulator-5554 --json
```

When a selector times out in an independent Android runner, the CLI checks
the default package process before stopping the app. A confirmed absence
reports `APP_EXITED`. A live process or an inconclusive process query leaves
`MISSING` intact. Custom launchers with a different process name should
check that process separately.

Omit the flag for an APK already signed by your host. Snapshots still
require a debug build. See [the conversation check](../scripts/inbox/README.md)
for an example with a virtualized list, network images, tabs and text input.
The [four-tab app](../scripts/layout/README.md#switch-between-retained-pages)
combines layout assertions, native scroll actions and edits to 100,000 rows.
The same steps run in each host through the public CLI.

## Compare rendered pixels

Use logical distances for cross-platform layout checks. Use screenshots when
a defect can hide inside a correctly sized control, such as clipped text.
Keep an independent reference for each combination of OS, renderer, window
or device size, pixel density, theme, locale, font settings and driver version.

In the [layout example](../scripts/layout/README.md), wait for the content
to appear, then capture just the labeled controls. A full window can include
the title bar, system clock, focus rings or other changing content.

```rust
#[rnkit_test::ui]
fn note_details(app: &App) {
    app.expect_text("Cover");
    app.element("note.header").expect_snapshot("header");
    app.button("Expand").press();
    app.element("note.title").within(2).expect_right_of("note.cover", 24);
    app.element("note.title").expect_snapshot("title");
}
```

```sh
rnkit test note_details --target web --browser chromium --locked --snapshots wide-light --json
```

1. Start with a dedicated test app and synthetic data. Give each step a
   distinct name. Capture needs both an `expect_snapshot` step and
   `--snapshots PROFILE`. A profile separates reference files. It does not
   change the device settings. Names and profiles accept 1–64 lowercase ASCII
   letters, digits, underscores and hyphens. A scenario can capture 16 images.
2. On the first run, expect a nonzero exit and `NO_BASELINE`. Inspect each
   `actual` PNG in `ui.snapshots` before copying it to the listed `baseline`
   path. For the header above that path is
   `tests/snapshots/web/chromium/profile-wide-light/case-note_details/shot-header.png`.
   Paths are relative to the app manifest directory. Commit reviewed
   references alongside the test. The CLI never writes to the reference tree.
3. Repeat the same command. An exact match reports `matched` with zero changed
   pixels. A different rendering returns `SNAPSHOT_MISMATCH`. Open the
   `expected`, `actual` and `diff` images under `target/rnkit/test-results/`.
   A fresh folder preserves earlier failures. These files may contain text
   shown in the app. Review them locally before sharing them.

`app.expect_snapshot("expanded")` captures the test window or browser viewport.
`app.element("note.title").expect_snapshot("title")` requires a unique ID.
Wait for stable content with a text, state or geometry assertion after each
interaction. Disable moving content in the fixture. A snapshot does not
wait for an arbitrary animation, clock or network fetch to settle.

| Driver | Capture scope and additional requirements |
| --- | --- |
| macOS | ScreenCaptureKit, macOS 14 or later, a single visible app window and existing screen capture permission |
| Windows | Windows Graphics Capture on the launched window, Windows 10 build 19041 or later, .NET 8 and a compatible graphics device |
| iOS | XCTest on a simulator, a single foreground app window with no keyboard or alert |
| Android | PixelCopy of the focused activity on API 28 or later. Use a debuggable APK and the same debug signing key for the temporary runner. Secure windows are excluded. |
| Web | Playwright viewport or visible element on the temporary site. The caret is hidden during capture. |

The Android image runner instruments the debug app to read its own window.
Ordinary Android steps without images use an independent runner package.
Android release builds with snapshots return `SNAPSHOTS_REQUIRE_DEBUG`.
The drivers do not fall back to a desktop or device-wide screenshot.

Comparison uses decoded RGBA pixels. Fully transparent RGB values are
ignored. A resize counts all pixels outside the intersection of the frames.
Images must be PNG files up to 48 MiB with each side between 1 and 8192
pixels and at most 16,777,216 pixels in total. An invalid capture or reference
reports `SNAPSHOT_UNAVAILABLE`. Pink marks changed pixels. For very different
aspect ratios the difference image alone can be reduced to half size.
`changedPixels` always counts the original pixels.

Comparison happens after playback. A driver failure remains the primary
result even when a previous image differs. Otherwise `ui.observed` records
the number of steps played, `ui.completed` stops before the first image
failure and `ui.snapshots` lists every completed capture.

## Read a result

`--json` writes one result to stdout. Build and driver logs go to stderr.
Check the exit status, `ok`, `ui.status` and the completed step count. A build
can succeed before a driver fails. On a failed action, `ui.failedStep.number`
counts from one and `ui.completed` counts only earlier successful steps.
`MISSING`, `AMBIGUOUS` and `STATE` separate a missing element, multiple
matches and a control that never reached the requested state. An unavailable
device, driver, permission or unsupported host does not count as a pass.

To exercise ID matching and ambiguity on a disposable app from the SDK source
tree, run `RNKIT_CHECK_UI=1 sh tools/rnkit/check-build.sh macos`. Choose another
platform as needed. `RNKIT_DEVICE` and `RNKIT_BROWSER` select the test device or
browser for that script.
