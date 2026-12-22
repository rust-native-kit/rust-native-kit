# Crash reports

Learn what went wrong in an app that people already use. Add `"crash"` to the features of `rust-native-kit`.

```rust
use rust_native::{crash, prelude::*};

#[screen]
fn home() -> impl View {
    on_appear(|| {
        crash::start();
        task(async {
            for report in crash::pending() {
                if send_report(report.clone()).await.is_ok() {
                    crash::forget(report.id);
                }
            }
        });
    });
    text("Hello")
}
```

`send_report` is your own [API function](api-functions.md). Nothing leaves the device by itself, and the reports stay there until `forget`. The newest 20 are kept.

| | Panic in Rust | Crash outside Rust | App does not answer |
| --- | --- | --- | --- |
| iOS, macOS | yes | yes, from MetricKit | yes |
| Android | yes | yes, from Android 11 | yes, from Android 11 |
| Windows | yes | no | no |
| Web | yes | errors of scripts | no |

- `kind` is `Panic`, `Native`, `Hang` or `Script`. A panic that the app survived, as in a failed task, is reported too.
- The system reports a native crash only at a later start, and Apple's report can take a moment after it. Ask `pending` again later or at the next start.
- On Android a panic that ended the app can come twice: once from Rust and once from the system.
- The message of a panic can hold what your app put into it. Look at your own panics before you send personal data to a server, and name crash data in the privacy details of the stores.

## Read a trace

A released app has no names in it. Each line gives the file and the address inside it:

```text
App +0x1a2b3c
```

Look the address up in the symbols of the same build. On Apple systems use `atos -o App.app.dSYM/Contents/Resources/DWARF/App -arch arm64 -offset 0x1a2b3c`, and on Android `llvm-symbolizer --obj=<unstripped library> 0x1a2b3c`.
