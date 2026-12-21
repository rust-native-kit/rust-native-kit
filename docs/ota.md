# Over-the-air updates

Fix a released app without a new store build. The app downloads the update in the background and uses it from the next launch.

Updates are off until you turn them on. They are experimental, so try a full update and a failed one on every platform before you ship them.

Keep the store build's `Cargo.lock` with its source. The original releases
through 0.1.3 used screen format 4. Versions 0.1.4 and 0.1.5 shipped with
format 5. Versions 0.1.6 and 0.1.7 shipped with format 6 for drawers,
configured sheets and editor fonts. Versions 0.2 and 0.3 use format 7 for native
bounds, animation curves, keyboard overlay and floating sheet handles.
Ship a [new store build](./start/upgrade#store-builds-and-ota) before sending
format 7 updates. A format 6 host rejects them.
For an older build, restore its lockfile before packing a fix. Resolving
dependencies again can select a newer bridge even if the app names an older
kit. Check the actual format against the store build record.

## What an update can change

| In an update | In a new store build |
| --- | --- |
| Screens, texts, colors and layout | Images and other packaged files |
| Handlers and the rest of your Rust code | Permissions, entitlements and the native project |
| Navigation between screens | Native code and packages, and a new kit version |

A function marked [`#[api]`](/guide/api-functions) belongs to the store build. An update can call the ones that the app has, and an app refuses an update that needs one it does not have or one that changed.

An update can also change the layout, inputs and event handlers of a
[registered platform view](/native/#hot-reload-for-a-platform-view).
`rnkit ota pack` lists the required `#[native_view]` factories and their
versions and can [check them against a store build](#check-a-store-build).
Before showing the first screen, the app checks every imported
factory, including those used on later screens. Adding or changing a native
factory requires a new store build.

Updates work on iOS, Android, macOS and Windows. A website needs none: publish it again.

The app from the store runs as machine code. An updated app runs the new screens in an interpreter, which is slower for heavy computation. Put the same fix in your next store build.

Follow the rules of each store. Both Apple and Google limit what an app may change after review.

## How it works

1. You build and sign the update on your machine with `rnkit ota pack`.
2. You put the files on your own HTTPS server. RNKit runs no service.
3. After a start, the app asks your server for a newer version, checks its signature and stores it.
4. The next launch uses it. A new update is on trial until it has run for ten seconds. If the app fails in that time, it goes back to the last update that worked, or to the version from the store.

After the trial the update stays. Closing the app early does not take it away.

A rollout percentage lets you send an update to a part of your users first.

## Enable updates for a native release

Add the following tables to the app's Cargo.toml. Use your app identity
and the 64 hex characters printed by `rnkit ota public` for the offline
root. Include only targets enabled for this app. Each URL names a directory
on your own HTTPS server. It must serve `latest.json` and `patches/`
directly, without redirects, credentials or a query string.

```toml
[package.metadata.rnkit.ota]
app_id = "dev.example.notes"
root = "<root public key in hex>"
host_api = 1
code_version = 100

[package.metadata.rnkit.ota.feeds]
ios = "https://updates.example.org/notes/ios"
android = "https://updates.example.org/notes/android"
macos = "https://updates.example.org/notes/macos"
windows = "https://updates.example.org/notes/windows"
```

Run `rnkit doctor --target ios` to check the configuration and `rnkit build ios`
to build that release. The build enables the interpreter and update client
only for configured release targets. Android receives the INTERNET
permission in the generated manifest overlay if needed. Development
sessions use their local VM transport. Web deployments use their normal
site assets. Omitting the OTA tables keeps automatic checks off.

The native host opens its private store offline. After mounting the root it
schedules a UI callback after 32 ms. This approximates first presentation
and cannot verify display of a physical frame. A new patch must remain
healthy for ten seconds after that callback. That confirms it, and a
confirmed patch is not on trial again. An exit before confirmation looks
the same as a crash, including a quick normal close, so the next launch
tries the patch once more. A second exit before confirmation rejects it.
A VM input failure immediately mounts the packaged root and retires the
failed version, even after confirmation. The next launch can use the
previous confirmed patch. Rollback does not undo application database
changes.

After native startup or successful confirmation, a worker checks the feed
once. The installation keeps a random bucket from 0 to 99. A rollout of 20
includes values 0 through 19. A rollout of zero pauses new downloads.
Already staged or active versions remain in place. Publish the signed
artifact before its index. Ship a higher code version to replace a bad
release. Keep the signing seeds outside both the app and the feed.

## Check a store build

An OTA-enabled native release built with `rnkit build` writes a local
record of the app's registered functions and platform views. For an iOS
device build at code version 100, the file is
`target/rnkit/ota/hosts/ios/100.json`. An iOS simulator build leaves this
file alone. For Android, the record contains only registrations present
in every configured ABI.

**Archive the JSON with the binary you submit to the store.** Cleaning the
project removes the local copy. Rebuilding the same target and code version
can replace it. The file contains the public root key and full registration
keys. Keep it in trusted build storage outside the feed.

`rnkit ota pack` automatically looks for the record matching the target
and bundled `code_version` in Cargo.toml. It checks the compiled update
before reading the signing seed or creating the release directory.
`rnkit ota verify` authenticates the supplied patch and checks its imports
against the same record. The checks cover app ID, public root, platform,
host API, code version, bridge and bytecode versions, and every imported
`#[api]` and `#[native_view]` key. This includes shared Rust code covered by
[the package key](/guide/api-functions#updates-over-the-air). The record
may contain additional functions that the update never calls.

To check archived releases in CI, pass `--store-build` to both commands.
Explicit paths replace the automatic lookup. Repeat the option for every
build that must accept the update. With the signing files from the
[local example](#make-a-local-release-candidate), run

```sh
rnkit ota pack --target ios --code-version 101 \
  --store-build releases/ios/99.json --store-build releases/ios/100.json \
  --signer-seed-file "$SIGNER_FILE" --certificate certificate.json \
  --expires "$expires" --out candidate
rnkit ota verify --target ios --index candidate/latest.json \
  --image candidate/patches/*.patch \
  --store-build releases/ios/99.json --store-build releases/ios/100.json
```

A missing explicit file, unreadable record or incompatible build fails
the command. If there is no automatic record and no explicit path, the CLI
warns and continues with the existing signing and verification checks.
This supports older SDKs and custom hosts. A successful signature check
alone cannot confirm which native functions an installed app has.
The app still checks the update on the device.

## Make a local release candidate

Keep two separate Ed25519 seeds outside the application tree. Each file
contains exactly 32 random bytes. On Unix, give access only to the owner.
Keep the root seed offline. Exchange only public keys and the certificate
between the authority and release environments. The following commands
show the complete flow for a local test. Set `ROOT_FILE` and `SIGNER_FILE`
to the respective seed paths. Use a fresh output directory.

```sh
app_id=dev.example.notes
root=$(rnkit ota public --seed-file "$ROOT_FILE")
signer=$(rnkit ota public --seed-file "$SIGNER_FILE")
expires=$(($(date +%s) + 86400))
rnkit ota authorize --root-seed-file "$ROOT_FILE" --app-id "$app_id" \
  --signer "$signer" --epoch 1 --expires "$expires" --out certificate.json

rnkit ota pack --app-id "$app_id" --root "$root" --target ios --host-api 1 \
  --code-version 101 --signer-seed-file "$SIGNER_FILE" \
  --certificate certificate.json --expires "$expires" --out candidate
rnkit ota verify --app-id "$app_id" --root "$root" --target ios --host-api 1 \
  --installed 100 --index candidate/latest.json --image candidate/patches/*.patch
```

Keep the root public key pinned in the native binary. Increment the signer
epoch for key rotation. Use increasing code versions across native releases
and patches. The host API number represents the native features that the
guest requires. Changing the native code, entitlements, assets or host API
requires a new native build.

With metadata configured, `pack` and `verify` read the app ID, host API
and public root from Cargo.toml. Conflicting overrides are rejected.
Verification defaults to the packaged version. When verifying another
installation, supply its version with `--installed`.

## Custom host lifecycle

Generated hosts handle these steps automatically. For a custom host,
wire up the same behavior as follows.


1. Add `rnkit-ota` with feature `host` to the native host crate. Add `https`
   for the optional blocking client. Keep signing tools outside the host.
2. Construct `Host` with the app ID, target, host API, packaged code version
   and pinned 32-byte root public key. Call `Store::open` with a dedicated
   private persistent directory per application and target. The store
   manages its own files, including removal of obsolete numbered patches.
3. On the UI thread call `Store::activate()` once before mounting the
   first root. Retain the returned `Launch` for the root lifetime. Mount
   the bundled app as usual. If the store cannot be opened, continue with
   the packaged root. A patch that fails to start can fall back to a
   previously confirmed image or the bundled app.
4. Call `Launch::first_frame_presented()` after the first visible frame.
   On the same UI thread call `Launch::confirm()` after ten healthy
   seconds. Only a new patch needs it: `Launch::on_trial()` tells, and
   `confirm()` does nothing for a patch confirmed on an earlier launch.
   If the process exits before confirmation, the next launch tries the
   patch once more. The second such exit rejects it.
5. If an embedded event fails, use `Launch::reject_failed()` to persist
   the failure even if the update was already confirmed. Apply the
   fallback renderer commands before accepting further input.
6. After startup, run `store.check_https(base_url, bucket)` on a worker,
   or use `check_with` to supply a downloader. Use a stable installation
   bucket from 0 through 99. The client checks the signed index, rollout,
   target, version and format before fetching a size-limited artifact.
   The store rechecks the signature and image digest on launch. Expiry
   applies to new downloads so an existing install can start offline.

Use only trusted application code. The update path shares the guest ABI
and its limitations with the VM. A release must be tested on its actual
native target. No distribution service or rollout is configured by default.

To exercise a candidate in the SDK's test renderer, use an iOS fixture
with code version 101, host API 1 and rollout enabled. Run from the SDK
checkout with the absolute candidate directory and its public key.

```sh
RNKIT_TEST_OTA_APP="$app_id" RNKIT_TEST_OTA_ROOT="$root" \
RNKIT_TEST_OTA_DIR="$candidate_dir" \
cargo test -p rnkit-ota --features host --test pack -- --ignored
```


With OpenSSL on PATH, run the local HTTPS tests using a temporary
certificate. The tests leave system trust unchanged. They exercise a
full ten-second trial, a truncated download, an event failure and an
offline relaunch of the last confirmed screen in the test renderer.

```sh
cargo test -p rnkit-ota --features https,host local_feed -- --ignored
```
