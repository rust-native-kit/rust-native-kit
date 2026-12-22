# Release an app

Sign an app for a store or for other computers, and check it before the upload.

## Check it first

```sh
rnkit doctor android --release
```

It names what a store refuses or people would notice: the identifier of the starter, the icon of the kit, a missing key, or a variable that points to your own computer. A line with `!` is advice, and a line with `✗` stops the release. The command ends with an error while one is left.

Give it the environment that you release: `rnkit doctor ios --release --env staging`.

## Raise the version

```toml
[package]
version = "1.2.0"

[package.metadata.rnkit.app]
id = "com.example.notes"
build = 14
```

`version` is what people see. `build` counts the uploads, and a store takes each number once. See [App settings](settings.md#identifier-and-version).

## Sign it

```sh
rnkit build ios --ios-device --signed       # App.ipa
rnkit build android --android-bundle --signed  # App.aab
rnkit build android --signed                # App.apk
rnkit build macos --signed                  # App.zip
rnkit build windows --windows-msix --signed # App.msix
```

Without `--signed` the output stays unsigned, as before.

### iOS

```toml
[package.metadata.rnkit.ios]
team = "ABCDE12345"
# distribution = "ad-hoc"   # app-store, ad-hoc, enterprise or development
```

Xcode signs the app and creates a missing certificate or profile. Sign in once under Xcode, Settings, Accounts. On a server give it a key of App Store Connect instead:

| Variable | Value |
| --- | --- |
| `RNKIT_APPLE_KEY` | Path of the `.p8` file |
| `RNKIT_APPLE_KEY_ID` | ID of the key |
| `RNKIT_APPLE_KEY_ISSUER` | Issuer of the key |

Send the `.ipa` with [Transporter](https://apps.apple.com/app/transporter/id1450874784). RNKit uploads nothing.

Every iOS build contains a [privacy manifest](https://developer.apple.com/documentation/bundleresources/privacy-manifest-files) with the system functions that the kit uses. Add what your app collects under Apple's names:

```toml
[[package.metadata.rnkit.ios.privacy.NSPrivacyCollectedDataTypes]]
NSPrivacyCollectedDataType = "NSPrivacyCollectedDataTypeEmailAddress"
NSPrivacyCollectedDataTypeLinked = true
NSPrivacyCollectedDataTypeTracking = false
NSPrivacyCollectedDataTypePurposes = ["NSPrivacyCollectedDataTypePurposeAppFunctionality"]
```

A `PrivacyInfo.xcprivacy` in the Xcode project of the host replaces the generated one.

### Android

Create the upload key once and keep a copy. Google Play accepts later uploads only with the same key.

```sh
keytool -genkeypair -keystore ~/keys/notes.jks -alias upload -keyalg RSA -keysize 4096 -validity 10000
```

```toml
[package.metadata.rnkit.android.signing]
keystore = "/Users/me/keys/notes.jks"
alias = "upload"
```

The password never goes into a file. Set `RNKIT_ANDROID_STORE_PASSWORD`, and `RNKIT_ANDROID_KEY_PASSWORD` if the key has its own. A host that sets `signingConfig` itself also works: leave the table out. RNKit checks the signature of the result in both cases.

### macOS

For an app outside the App Store, name a Developer ID certificate from `security find-identity -v -p codesigning`:

```toml
[package.metadata.rnkit.macos]
identity = "Developer ID Application: Example (ABCDE12345)"
```

Apple also has to check the app, or macOS warns people about it. Save the account with `xcrun notarytool store-credentials notes`, then build with `RNKIT_NOTARY_PROFILE=notes`. RNKit waits for the answer and attaches it to the app.

### Windows

```toml
[package.metadata.rnkit.windows]
identity = "Example.Notes"
publisher = "CN=01234567-89AB-CDEF-0123-456789ABCDEF"
publisher_name = "Example"
```

Partner Center shows all three. The Microsoft Store signs the package itself, so an unsigned MSIX is enough there. For other downloads set `RNKIT_WINDOWS_CERTIFICATE` to a `.pfx` file whose subject is the `publisher`, and `RNKIT_WINDOWS_CERTIFICATE_PASSWORD` to its password.

## Keep the symbols

Copy the dSYM of iOS, `mapping.txt` of Android and the unstripped library for every release. A [crash report](../guide/crashes.md) is hard to read without them.
