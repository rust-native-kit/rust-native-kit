#!/bin/sh
# Exercise the installed routing starter (dev.rnkit.rnotes) on a booted simulator.
set -eu
device=${1:?Pass the simulator UDID}
kit=$(cd "$(dirname "$0")/../.." && pwd)
driver="$kit/tools/rnkit-ui-test/drivers/ios"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
project="$work/Runner.xcodeproj"
mkdir -p "$project/xcshareddata/xcschemes"
cp "$driver/project.pbxproj" "$project/"
cp "$driver/ScenarioTests.xcscheme" "$project/xcshareddata/xcschemes/"
cp "$kit/scripts/links/Routing.swift" "$work/Scenario.swift"
printf '{}\n' >"$work/request.json"
xcodebuild -project "$project" -scheme ScenarioTests -configuration Release \
  -destination "platform=iOS Simulator,id=$device" -derivedDataPath "$work/build" \
  -parallel-testing-enabled NO ARCHS=arm64 test
