#!/bin/bash
# 맥 위젯 확장을 만들어 앱 묶음에 넣고 서명한다.
# 사용: build-widgets.sh <앱.app> <앱 번들 ID> <자료 폴더 이름> <버전> <아키텍처...>
set -euo pipefail
app="$1"; id="$2"; data="$3"; version="$4"; shift 4
here="$(cd "$(dirname "$0")/../crates/um-app/widgets" && pwd)"
out="$(cd "$(dirname "$0")/.." && pwd)/target/widgets/$id"

xcodebuild -project "$here/UsageMeterWidgets.xcodeproj" -target UsageMeterWidgets -configuration Release \
  SYMROOT="$out/build" OBJROOT="$out/obj" ARCHS="$*" ONLY_ACTIVE_ARCH=NO \
  PRODUCT_BUNDLE_IDENTIFIER="$id.widgets" UM_DATA_DIR="$data" MARKETING_VERSION="$version" CURRENT_PROJECT_VERSION="$version" -quiet build

slices=()
for arch in "$@"; do
  swiftc -O -target "$arch-apple-macos14.0" "$here/reload.swift" -o "$out/reload-$arch"
  slices+=("$out/reload-$arch")
done
lipo -create "${slices[@]}" -output "$app/Contents/MacOS/usagemeter-widgets"

mkdir -p "$app/Contents/PlugIns"
rm -rf "$app/Contents/PlugIns/UsageMeterWidgets.appex"
ditto "$out/build/Release/UsageMeterWidgets.appex" "$app/Contents/PlugIns/UsageMeterWidgets.appex"

# 확장은 샌드박스 권한을 담아 이미 서명됐다. --deep으로 다시 서명하면 그 권한이 사라져 위젯이 뜨지 않는다.
codesign --force --sign - "$app/Contents/MacOS/usagemeter-widgets"
codesign --force --sign - "$app"
codesign --verify --deep --strict "$app"
codesign -d --entitlements - --xml "$app/Contents/PlugIns/UsageMeterWidgets.appex" 2>/dev/null | grep -q "com.apple.security.app-sandbox"
