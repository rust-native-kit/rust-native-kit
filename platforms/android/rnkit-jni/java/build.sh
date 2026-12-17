#!/bin/sh
# Compiles the Java helper that the crate embeds, for the JVM and for Android.
# Needs a JDK and the Android SDK (ANDROID_HOME) with build tools and a platform.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
out=$(mktemp -d)
trap 'rm -rf "$out"' EXIT
tools=$(ls -d "$ANDROID_HOME"/build-tools/* | sort -V | tail -1)
platform=$(ls -d "$ANDROID_HOME"/platforms/android-[0-9]* | sort -V | tail -1)
javac --release 8 -Xlint:-options -g:none -d "$out" "$here/dev/rnkit/jni/Callback.java" "$here/dev/rnkit/jni/Peer.java"
"$tools/d8" --release --min-api 26 --lib "$platform/android.jar" --output "$out" "$out/dev/rnkit/jni/Callback.class" "$out/dev/rnkit/jni/Peer.class"
cp "$out/dev/rnkit/jni/Callback.class" "$here/../src/proxy/Callback.class"
cp "$out/dev/rnkit/jni/Peer.class" "$here/../src/proxy/Peer.class"
cp "$out/classes.dex" "$here/../src/proxy/classes.dex"
