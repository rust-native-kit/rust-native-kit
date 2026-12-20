# Testing screen changes under interruption

Use a test screen with a fixed header, a tab selector, an editor, a scrolling
body and a fixed footer. Give each element a test ID. Record the visible
positions before the action, through the transition and after it ends.
Record the first responder, current route and result callback count as well.
An accessibility frame can report the final position while a layer is
still moving.

## Update ordering

- The native runtime applies content changes, delivers control actions in
  order and runs effects before finishing a renderer update. A resize
  reported while a window host is busy must reach the runtime before the
  next queued input. Consecutive wake requests can share one flush.
- The VM bridge validates a batch before applying it. A live reload also
  restores retained scroll offsets before calling `finish_updates`. A
  rejected batch must never finish an update.
- On hosts that collect commands, check the native controls after delivery.
  Finishing a batch does not mean the OS has presented a frame or completed
  an animation.

## Repeatable checks

- Run `cargo test --locked -p rust-native-kit --test regions --test pages --test presentations --test environment --test pressable` for routing, disposal, ownership and event tests.
- Run `cargo test --locked -p rnkit-vm-bridge --features host` for VM
  installation, reload and incremental updates. Use the
  [editor focus scenario](../scripts/fields/README.md) to check focus
  across two mounted controls.
- On macOS, run `scripts/layout/transitions_ios.sh <booted-iphone-udid>`. This
  installs a temporary simulator app using the checkout's UIKit bridge.
  It checks the incoming size at blur, the position of a persistent header
  during an unanimated replacement, a second swap before completion,
  resize during a delay, independent layer animation, sheet teardown and
  focus during and after dismissal. The sheet test also checks that UIKit
  sends no keyboard hide notification between compatible editors. The
  script cleans up its own app.
- Use [layout scenarios](../scripts/layout/README.md) for platform bounds.
  Repeat interaction tests with a compiled screen and a live VM screen.
  Keep the same input sequence for both. Capture video when timing matters.
  A passing host build alone gives no evidence about intermediate frames.

## Interaction matrix

These are test cases to run when changing a renderer. They are not a record
of executions. Each row gives an action and the observable pass condition.
The linked reports are examples of failures in other projects. They do not
establish which RNKit versions are affected.

| Test | Trigger | Check throughout the change | Reference |
| --- | --- | --- | --- |
| K1 | Switch from a focused editor to shorter and taller siblings using `switch_view`, `when` and a stack pop | Fixed controls stay in place. A page with a fade starts at its final width. Test both keyboard policies. | [UIKit layout](https://developer.apple.com/documentation/uikit/uiview/layoutifneeded%28%29) |
| K2 | Transfer focus A → B → A, drag, tap the background, refocus and submit with Return or a button | Drag preserves focus. A background tap releases it. One submission on the first tap. No hide and reopen between compatible editors. | [Flutter issue 184875](https://github.com/flutter/flutter/issues/184875) |
| K3 | Type Korean with active composition, rotate, select all and submit. Repeat with paste, emoji and dictation. | Composition and selection survive a resize. Marked text does not trigger a premature submit. | [UIKit text input](https://developer.apple.com/documentation/uikit/uitextinput) |
| K4 | Switch between plain and secure input, show password suggestions and dismiss them | The change in keyboard height leaves no permanent gap or duplicate edit. | [React Native issue 45347](https://github.com/react/react-native/issues/45347) |
| K5 | Dock, undock and split an iPad keyboard, then connect hardware input | Only the intersecting area of the current window affects layout. Check the chosen floating keyboard policy. | [Apple keyboard guide](https://developer.apple.com/videos/play/wwdc2023/10281/) |
| K6 | Hide the IME using Back, then press Back again. Repeat with emoji and suggestion rows. | The first action dismisses the IME. One subsequent back action changes at most one page. | [Android IME](https://developer.android.com/develop/ui/views/layout/sw-keyboard) |
| S1 | Close a sheet above a focused field by submit, cancel, swipe and accessibility escape | The sheet contents stay visible through dismissal. One result reaches its owner. The background is usable again. | [UIKit dismissal](https://developer.apple.com/documentation/uikit/uiadaptivepresentationcontrollerdelegate/presentationcontrollerdiddismiss%28_%3A%29) |
| S2 | Cancel a swipe halfway, dismiss again, then immediately present a second sheet | A cancelled gesture preserves the first sheet. No orphaned dimming layer, lost input or delayed dismissal of the second sheet. | [React Native Screens issue 2454](https://github.com/software-mansion/react-native-screens/issues/2454) |
| S3 | Scroll a long sheet, focus the last field, switch content height and rotate | The editor stays reachable, the grabber stays fixed, the background does not shift. Check fixed, fit and capped heights. | [Bottom Sheet issue 1934](https://github.com/gorhom/react-native-bottom-sheet/issues/1934) |
| S4 | Dismiss a sheet and open a page with an editor. Repeat while the sheet is still appearing. | No empty sheet, stray focus request or duplicate route. Verify the [first responder](https://developer.apple.com/documentation/uikit/uiresponder/resignfirstresponder%28%29) changes once. A cancelled focus request cannot steal focus back. | [Apple transition cancellation](https://developer.apple.com/documentation/uikit/uiviewcontrollertransitioncoordinatorcontext/iscancelled) |
| P1 | Press back four times during a slide, then reverse direction halfway through the next slide | Only the current pair of pages is visible. No stale page accepts taps. The final route matches accepted events. | [Android ViewGroup](https://developer.android.com/reference/android/view/ViewGroup.html) |
| P2 | Begin interactive back, reverse direction, cancel near both ends, then complete | A cancelled gesture restores the original page, offsets, accessibility and focus. Completion pops once. | [Android predictive back](https://developer.android.com/guide/navigation/custom-back/predictive-back-gesture) |
| P3 | Start a delayed transition, switch tabs before it begins, then resize | No old snapshot, delayed animation or clipping state leaks into the new layout. Independent content animations continue. | [UIKit rotation](https://developer.apple.com/documentation/uikit/uicontentcontainer/viewwilltransition%28to%3Awith%3A%29) |
| P4 | Open a link or restore navigation while a modal, drawer or nested tab owns Back | Only the active surface can receive input. Restoration does not replay the entrance animation. | [Page tests](../crates/rust-native-kit/tests/pages.rs) |
| R1 | Rotate both directions during focus, blur, swipe and modal dismissal | No stretched old surface. Values and route survive. Fixed controls return to baseline in the original orientation. | [Orientation report](https://github.com/software-mansion/react-native-screens/issues/3831) |
| R2 | Resize a split window continuously, cross a breakpoint and change fold posture | Insets and dimensions describe the same window. No duplicated panel or loop of rebuilds. | [Android multi-window](https://developer.android.com/develop/ui/views/layout/support-multi-window-mode) |
| R3 | Change between gesture and three-button navigation, landscape cutouts and a hidden status bar | A full background reaches the edge. Explicit padding is applied once. Hit targets stay clear of gestures. | [Android edge-to-edge](https://developer.android.com/develop/ui/views/layout/edge-to-edge), [UIKit safe area](https://developer.apple.com/documentation/uikit/uiview/safeareainsets) |
| R4 | Move a Mac window between displays and resize it during a transition | The new scale and window bounds take effect together. Check title bar offsets and pointer hit targets. | [AppKit backing properties](https://developer.apple.com/documentation/appkit/nswindowdelegate/windowdidchangebackingproperties%28_%3A%29) |
| R5 | On Windows move between monitors with different DPI, snap the window and open the touch keyboard | Use the current window's units. Check hit targets, occlusion and focus after the keyboard hides. | [Microsoft DPI guidance](https://learn.microsoft.com/en-us/windows/win32/hidpi/high-dpi-desktop-application-development-on-windows), [input pane](https://learn.microsoft.com/en-us/uwp/api/windows.ui.viewmanagement.inputpane) |
| R6 | On mobile web zoom, scroll the address bar and open the software keyboard | Compare layout and visual viewport bounds. Ensure the footer is reachable and zoom remains available. | [VisualViewport](https://developer.mozilla.org/en-US/docs/Web/API/VisualViewport) |
| L1 | Background during a transition, resume, then repeat with Android activity recreation | No duplicate callbacks or stale native handles. Check saved state separately from in-memory state. | [Android configuration changes](https://developer.android.com/guide/topics/resources/runtime-changes) |
| L2 | Use browser Back and Forward during an animation and on a restored page | The URL, selected page and active listeners agree. Cancellation also removes temporary layers. | [Browser cache](https://developer.mozilla.org/en-US/docs/Glossary/bfcache), [animation cancellation](https://developer.mozilla.org/en-US/docs/Web/API/Element/animationcancel_event) |
| L3 | Hot reload during a gesture, an IME composition, pending async work and a route replacement | One live owner per callback. Old input and completed tasks cannot mutate the replacement. | [Runtime tests](../crates/rust-native-kit/tests/environment.rs) |
| A1 | Repeat with reduced motion, RTL, large text and screen reader focus | No animation is required for cleanup. Focus stays on visible content. Long labels remain reachable. | [Apple reduced motion](https://developer.apple.com/documentation/UIKit/UIAccessibility/reduceMotionStatusDidChangeNotification), [Flutter accessibility](https://docs.flutter.dev/ui/accessibility) |
| A2 | Tap, drag outside, cancel, scroll from a button and add a second pointer. Repeat with keyboard activation. | Each accepted tap activates once. Cancellation and scrolling do not submit. | [Press tests](../crates/rust-native-kit/tests/pressable.rs) |

For a failure, keep the OS version, window size, input method, build mode,
timing, route before and after, and a short recording with test data.
Repeat the failing sequence and the inverse sequence after fixing it.
