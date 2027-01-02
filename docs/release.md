# Release the kit and rehearse it locally

This page describes how a release finds the packages that changed, and two
ways to try a fresh application before it: a portable SDK with local path
dependencies, and the normalized packages of a registry installation. Only
`scripts/kit.py publish` without the rehearsal settings sends anything to the
registry.

## Release only what changed

Every package in a checkout carries the version of the kit, but a package is
published with that number only in a release in which it changed. The others
stay on the registry at the version of their last release, and
`[workspace.dependencies]` names that version as the lowest one that fits.
`rust-native-kit`, `rnkit`, `rnkit-test`, `rnkit-platform`, `rnkit-build`,
`rnkit-dev`, `rnkit-api`, `rnkit-game` and the tools for games (`rnkit-studio`,
`rnkit-game-build`, `rnkit-game-profiler`, `rnkit-asset-compiler` and
`rnkit-shader-compiler`) are published in every release: an app, a game or the
CLI names them with the version of the kit.

```sh
python3 scripts/kit.py status      # what this release would publish
python3 scripts/kit.py prepare     # next version, lowest versions, lock files
# test, rehearse as below, commit
python3 scripts/kit.py publish     # the packages that changed, in order
```

`status` and `prepare` pack the checkout the way Cargo publishes it and compare
each package with its newest version on the registry. A package counts as
changed when a file differs, apart from its own version and the lowest versions
it names for the other packages of the kit.

Within one line of versions (`0.3.x`, later `1.x`) the CLI and an app of
different releases must work together. A change to what they exchange, such as
the bytecode of hot reload or the inspection protocol, starts the next line. A
test in `tools/rnkit-dev` fails until the line changes with it.

When a new line is needed, pass its first version explicitly, for example
`python3 scripts/kit.py prepare --version 0.3.0`. This updates the internal
requirements before Cargo reads the workspace. Every public package needs
a release on that line, including unchanged leaf dependencies. A retry
skips the versions that are already available. Publish the CLI last so
that an upgrade can resolve the app dependencies immediately.

Before a release, check that an app of the last one still builds. The
[push checks](../.github/workflows/checks.yml) run the same commands.

```sh
python3 scripts/compat.py prelude  # a new name can hide a module of an app
python3 scripts/compat.py apps     # examples of the last release, built with this checkout
python3 scripts/compat.py starters # every app that rnkit init makes
sh scripts/newest.sh               # the newest outside packages, as a new app gets them
python3 scripts/compat.py api      # needs cargo install cargo-semver-checks
python3 scripts/compat.py hosts    # add --write after a change to a host template
```

`prelude`, `apps` and `api` fail for a change that needs a new line.

To try a release before anything is sent, run a copy of the registry and
publish into it. Cargo reads the copy through a `CARGO_HOME` of its own, as
`scripts/registry_copy.py` describes.

```sh
python3 scripts/registry_copy.py "$scratch/registry" 4873 &
export KIT_INDEX=http://127.0.0.1:4873/index/
export KIT_DOWNLOAD='http://127.0.0.1:4873/dl/{name}/{version}'
export KIT_PUBLISH_DIR="$scratch/registry" KIT_CARGO_HOME="$scratch/cargo-home"
python3 scripts/kit.py publish
# then, with CARGO_HOME="$scratch/cargo-home": cargo install rnkit --locked,
# upgrade an app made with the release before, and build it
```

### Before and after a release

- One person or session publishes at a time. A version that reached the registry
  cannot be replaced, so others keep their work on a branch until it is done.
- Collect small changes and release them together. Publish a correction alone
  when an app cannot build or loses data without it.
- Before: run the checks above and the tests on a Mac, then build a real app
  with the checkout for each target that it ships.
- After, with the CLI from the registry: make a new app and build it, and run
  `rnkit upgrade` and `rnkit dev` in an app of the last release. Do this on a
  Mac and on Windows.

## Build from the packaged crates

Use Python 3.11 or later and the Rust toolchain in the [project](../README.md).
Start in a checkout with source files and the generated catalogs present.
`cargo fetch` may need network access. Run the other Cargo steps with a warm
cache. No global Cargo configuration is modified. Choose new output paths each
time. Keep the verification directory outside any Rust workspace.

```sh
set -e
cargo fetch --locked
python3 scripts/test_release.py
scratch="$(mktemp -d)"
preview="$scratch/preview"
verified="$scratch/unpacked sources"
python3 scripts/release.py pack "$preview"
python3 scripts/release.py verify "$preview/archives" "$verified" --release
```

* `pack` checks the package set, crate versions, direct path dependencies and
  that each names the others from a version of the same line. It runs Cargo packaging with a private patch
  table and a locked dependency graph. Examples and the browser test crate
  are excluded. The script accepts local changes. Review the actual inputs
  before preparing a public release. See `archives/packages.json` for hashes,
  package sizes, SDK inputs, publishing status and missing license information.
* `verify` checks the digests and package manifests. It extracts regular files
  inside their expected package directories. A local `.cargo/config.toml` maps
  unpublished versions to these unpacked files. Cargo builds the CLI using
  the normalized manifests, runs a catalog query, generates a new
  `--registry --ai` project and verifies the source of every SDK dependency in
  that graph. The project has its own lockfile. It runs the app tests. Add
  `--target web --target macos`, for example, to build those hosts too.
  Target toolchains may use their own caches or download dependencies.
* A successful rehearsal tests the local resolution path. Check actual name
  availability, registry policies, license terms, source provenance, the
  order of publishing and the clean release revision before publishing.
  Never use this rehearsal as proof of a live registry installation.

If you change the public Rust API, run `python3 scripts/release.py refresh-api`
and review the updated common catalog before packing. Native tables have their
own generators. Run the [catalog tests](../.github/workflows/ci.yml).

## Create and relocate a portable SDK

Use the release executable produced by the verification build. Do not change
the workspace inputs between packing and bundling. The SDK uses the packaged
source files with their original workspace manifests, a pruned lockfile, the
shared native catalogs, example references and a matching CLI.

```sh
dist="$preview/portable"
python3 scripts/release.py sdk "$preview/archives" "$verified/bin-build/release/rnkit" "$dist"
(cd "$dist" && shasum -a 256 -c *.sha256)
mkdir "$scratch/SDK Installation"
tar -xzf "$dist"/*.tar.gz -C "$scratch/SDK Installation"
python3 scripts/release.py smoke "$scratch/SDK Installation/rnkit" "$scratch/New App" --target web
```

On Linux use `sha256sum -c`. On Windows use the corresponding `rnkit.exe`.
The optional `sdk --windows-x64` flag can bundle a separately built x64 Windows
CLI on another host. It checks the PE machine type. Run the resulting SDK on
Windows to verify the executable, version, catalogs and app build. A CLI is
specific to its host. The SDK sources can cross-compile to supported targets
using the [installed toolchains](sdk.md).

Compare the outer archive hash with an independently trusted copy before
extracting an SDK received from another machine. A checksum alongside a local
archive detects corruption. It does not authenticate the publisher.
The archive writer normalizes entry order, times, owners and executable bits
for identical input files. Compiler outputs can still depend on the toolchain
and environment.

`smoke` expects a clean extraction. It checks the digest in `rnkit-sdk.json` and
all files listed in `rnkit-files.json` before running the CLI. It then checks that a fresh project selects the installed SDK
and verifies source references in all five native catalogs. Then it runs the
project query, app tests and the release builds selected with repeated
`--target` flags. Omit targets for a packaging-only check. The default
creates a reader in the directory you specify. The optional `--all-examples`
creates three projects there, each with its own Cargo lockfile. The check
compares the names of the installed UI tests with the commands in the
[SDK guide](sdk.md#run-the-example-apps), even on a build machine with no UI.

To drive all three projects, select one target and pass `--ui`. For example,
with Chromium and Playwright available to Node, use a fresh output directory.

```sh
python3 scripts/release.py smoke "$scratch/SDK Installation/rnkit" "$scratch/Browser tests" \
  --all-examples --ui --target web --browser chromium
```

For a native UI run use `--target macos` or `--target windows` instead of
the web target and browser. For a booted iOS simulator, use `--target ios
--device "$UDID"`. For an Android emulator, use `--target android --device
"$SERIAL" --android-test-key`. The temporary APK copy uses your local debug
key. The distribution APK stays unsigned. Run one driver at a time on each
device. See the [host setup](testing.md#run-on-a-host) before launching.

Each generated project keeps reports in `target/rnkit/reports/<target>/`.
They include local driver and device details. A release scenario must
complete every step. A missing driver, skipped test, wrong target or
shorter scenario fails the run. See the [reader checks](../scripts/reader/README.md)
and [list scenarios](../scripts/layout/README.md) for the individual commands.

## Compare SDKs for different hosts

Keep each archive beside its generated `.sha256` file. From a checkout run
the comparison before moving the packages to a release directory.

```sh
python3 scripts/release.py compare-sdks "$preview"/mac/*.tar.gz "$preview"/win/*.tar.gz
```

Pass at least two archives built for different hosts. This reads the archive
entries without extracting them. It checks the outer digests, the CLI and
file inventories, the version and the fingerprint of the source packages.
The CLI and host metadata differ. Every other file including SDK catalogs,
examples and Cargo.lock must agree byte-for-byte. The JSON reports each
archive's size, host and digests along with the common file count. It covers
local consistency. Run the installation and app checks separately on every
host before sharing an SDK.

## Windows packages

The default Windows build produces an unpackaged executable with adjacent
files and depends on the host's .NET runtime. For an x64 machine without a
separately installed .NET runtime, publish a portable folder as a ZIP.

```powershell
rnkit build --target windows --release --locked --windows-portable --json
Expand-Archive -LiteralPath target/rnkit/windows-portable/release/App.zip -DestinationPath Reader
& .\Reader\App.exe
```

Use a new extraction directory and keep its contents together. The ZIP
ships the Rust DLL, [WinUI](https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/self-contained-deploy/deploy-self-contained-apps)
and the [.NET runtime](https://learn.microsoft.com/en-us/dotnet/core/deploying/).
Refresh the runtime by rebuilding and redistributing the application. The
CLI creates a new publish directory for each archive and leaves the app's
editable host intact. Review additional native dependencies and sign the
application separately. The archive does not register URI schemes.

For package identity and protocol activation use a
[single-project MSIX](https://learn.microsoft.com/en-us/windows/apps/windows-app-sdk/single-project-msix)
on Windows x64. Choose one package option per build.

```powershell
rnkit build --target windows --release --locked --windows-msix --json
```

The result is `target/rnkit/windows-msix/release/App.msix`. The CLI signs the
package only with [`--signed`](start/release-app.md#windows) and never installs it. The package carries .NET, WinUI, the Rust
DLL and the app's resources. The Windows host references the
[WinUI component](https://learn.microsoft.com/en-us/windows/apps/windows-app-sdk/release-notes/windows-app-sdk-1-8)
of the Windows App SDK. Add other components in `hosts/windows/App.csproj`
as needed. A first build may need NuGet access to restore the runtime packs.

* Set the identity and publisher under `[package.metadata.rnkit.windows]` and
  `build` under `app`, or edit `hosts/windows/Package.template.xml` in source
  control and replace the preview values there before distribution. Preserve the display name tokens and the
  `<!-- rnkit:protocols -->` marker. The build fills them from
  `app.display_name` and `app.schemes`. Other application extensions survive
  the merge. Windows registers the protocols when the package is installed.
* Set `app.icon` to a square PNG. The three required MSIX logos use the
  RNKit icon when no icon is configured. The generated images live under
  `RnkitAssets` in the package so a project's own `Assets` folder remains separate.
* RNKit requests [static C runtime linkage](https://doc.rust-lang.org/reference/linkage.html#static-and-dynamic-c-runtimes)
  for release MSVC builds by default. Explicit CRT choices take precedence.
  When a Cargo configuration supplies its own compiler flags, RNKit leaves
  them in control. Inspect native extensions and verify the runtime
  dependencies on a clean PC before distribution.
* For a pre-existing app, compare a fresh Windows host and merge the
  `RnkitMsix` groups and WinUI dependency from `App.csproj`, then copy and
  customize the new package template. Building never replaces editable hosts.
  To exercise packaging locally from the SDK checkout, follow the
  [Windows package checks](../scripts/msix/README.md).

Use the appropriate [package signing process](https://learn.microsoft.com/en-us/windows/msix/package/signing-package-overview)
for the distribution channel. A sideloaded package needs a trusted signature
whose identity matches the manifest. Keep signing material outside the project.

## App release checklist

1. Run `rnkit doctor --target web --tools` or choose the actual target.
   Commit the app's dependency lock and review host identifiers, resources,
   permissions, signing configuration and third-party terms.
2. Use `rnkit test --locked --json`, then `rnkit build --release --locked --target web --json`.
   Check exit status, stage and artifact. A release build checks activated Cargo
   dependencies for RNKit development tooling, including indirect dependencies.
   It cannot audit third-party network behavior, custom host code or secrets in
   application data.
3. Inspect the staged output. Default Rust release options remap local source
   paths where applicable. Custom compiler flags, native compilers, assets
   and crash symbols need separate review. Serve only the web `site/` directory
   over HTTP with the correct Wasm MIME type. Keep `symbols/` private.
4. Exercise the delivered app. The macOS starter uses ad hoc signing. An iOS
   device build with `--ios-device` needs distribution signing and provisioning.
   For Android, `rnkit build --target android --release --locked` stages an APK.
   Add `--android-bundle` for a [Gradle app bundle](https://developer.android.com/build/building-cmdline)
   at `target/rnkit/android/release/App.aab`. Both outputs are unsigned without [`--signed`](start/release-app.md).
   New Android projects and newly added Android hosts set `shrink = true`
   in `[package.metadata.rnkit.android]` unless configured otherwise. RNKit enables
   [R8 code and resource shrinking](https://developer.android.com/topic/performance/app-optimization/enable-app-optimization)
   for release builds and writes its JNI rules to
   `target/rnkit/android/release/generated/extensions/rnkit.pro`. Extensions can
   declare Android `keep_classes` for extra JVM lookups. Test the optimized APK
   on a device and exercise those paths. A [temporary signed copy](testing.md#test-an-android-release-apk)
   can run a named scenario without a distribution key. Keep the matching
   `hosts/android/build/outputs/mapping/release/mapping.txt` privately with
   each release for readable JVM crash reports. Copy it before rebuilding.
   Use [bundletool](https://developer.android.com/tools/bundletool) to validate
   the AAB and build test APKs. See [Windows packages](#windows-packages)
   for an unsigned, self-contained MSIX. Publishing to a store or a public download
   location requires a separate release process.

### Verify iOS release symbols

New iOS hosts enable `DEPLOYMENT_POSTPROCESSING = YES`,
`STRIP_INSTALLED_PRODUCT = YES` and `STRIP_STYLE = debugging` on the App
target's Release configuration. Debug builds keep their symbols. To migrate
an existing host, set these values in Xcode and keep
`DEBUG_INFORMATION_FORMAT = dwarf-with-dsym` for Release. Save the dSYM
for each build before rebuilding or signing. Simulator and device products
have separate UUIDs even on an ARM64 Mac.

From the SDK checkout, check a generated app after both release builds.
The check compares architectures and UUIDs and looks for debug map records
and local paths in the executable.

```sh
python3 tools/rnkit/check-ios-release.py \
  "$APP/target/rnkit/ios/release/products/App.app" \
  "$APP/target/rnkit/ios-device/release/products/App.app"
```

### Check shipped images

Declare public images in the [app manifest](guide/images.md).
Inspect the generated files in `rnkit-images/` under the macOS app's
`Contents/Resources/`, the iOS app root, the Windows app directory,
the web site root or the Android assets. When serving the site, revalidate
assets whose bytes can change at the same path. The
[image check](../scripts/pictures/README.md) covers the build, loading and
returning to a previously displayed image.

### Android CPU targets

An app with no `abis` setting builds one ARM64 library. To use an
x86-64 emulator, set `abis = ["x86_64"]` under
`[package.metadata.rnkit.android]` in the app's Cargo.toml. For a single APK
or App Bundle with both 64-bit targets, set `abis = ["arm64-v8a", "x86_64"]`.

```sh
rustup target add aarch64-linux-android x86_64-linux-android
rnkit doctor --target android --tools
rnkit build --target android --release --locked --android-bundle
```

| [Android ABI](https://developer.android.com/ndk/guides/abis) | [Rust target](https://doc.rust-lang.org/rustc/platform-support/android.html) |
| --- | --- |
| `arm64-v8a` | `aarch64-linux-android` |
| `x86_64` | `x86_64-linux-android` |
| `armeabi-v7a` | `armv7-linux-androideabi` |
| `x86` | `i686-linux-android` |

With a connected Android device, `rnkit run` and `rnkit dev` choose the first
compatible ABI in the device's preferred order. They compile one library
per launch, including when the project lists several. The selection
lives in memory. Named UI tests keep an explicit set intact, and auto-select
a compatible ABI when the setting is absent. An explicit mismatch is
reported before the host build.

Use each ABI at most once. Each extra target adds a Rust compilation and
another native library to a universal APK. The generated Gradle host
packages all requested libraries in one build. All selected targets must
agree on native extensions because they share a JVM and manifest.
`rnkit check` resolves the target-dependent Cargo graph for each ABI.
`rnkit doctor --json` lists `rustTargets` and `rnkit build --json` lists
`triples`. The existing singular fields refer to the first target.

The CLI passes the [16 KB page size linker options](https://developer.android.com/guide/practices/page-sizes)
to the final Rust library. When shipping third-party libraries, also
check their ELF segments and the final APK. From the SDK source checkout,
run `python3 tools/rnkit/check-android.py path/to/App.apk arm64-v8a x86_64`
with the ABIs you selected. The same command accepts an AAB. It checks
the ABI set of the host, each host library's architecture and load
segments, other 64-bit libraries in the base module and the alignment of
uncompressed 64-bit libraries in APKs. Inspect any dynamic features
separately. Test the final APK on devices with both page sizes.

New Android hosts use the Rust linker's NDK revision and path for Gradle
too. For an earlier host, compare the `rnkitNdk` block in the current
[template](../tools/rnkit-build/templates/hosts/android/build.gradle).
Keep the unstripped Cargo output for [native crash symbolication](https://developer.android.com/build/include-native-symbols).
An AAB can contain separate debug metadata outside the installed libraries.
Pass `--stripped` to the check above to reject a static symbol table in a
shipped host library.
