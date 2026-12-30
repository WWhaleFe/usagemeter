#!/bin/bash
# 이 맥의 응용 프로그램 폴더에 UsageMeter.app으로 설치한다. 자료 폴더(UsageMeter-rs)와 번들 ID는 정식판과 다르다. 앱은 실행하지 않는다.
# 앱 이름에 한글을 넣으면 맥이 위젯을 실행하지 못한다(chronod "Client not authorized").
set -euo pipefail
cd "$(dirname "$0")/.."
export PATH="/opt/homebrew/opt/rustup/bin:$HOME/.cargo/bin:$PATH"
id="com.usagemeter.app.rs-dev"
version="$(sed -n '/^\[workspace.package\]/,/^\[/s/^version = "\([^"]*\)"/\1/p' Cargo.toml)"
(cd crates/um-app/ui-src && npm run build)
cargo build --release -q -p um-app
app="target/dev/UsageMeter.app"
rm -rf "$app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp target/release/usagemeter "$app/Contents/MacOS/"
cp crates/um-app/icons/icon.icns "$app/Contents/Resources/"
cp crates/um-app/Info.plist "$app/Contents/Info.plist"
for kv in CFBundleIdentifier="$id" CFBundleExecutable=usagemeter CFBundlePackageType=APPL CFBundleName="UsageMeter" CFBundleIconFile=icon.icns \
  CFBundleShortVersionString="$version" CFBundleVersion="$version" LSMinimumSystemVersion=14.0; do
  plutil -replace "${kv%%=*}" -string "${kv#*=}" "$app/Contents/Info.plist"
done
plutil -replace NSHighResolutionCapable -bool true "$app/Contents/Info.plist"
bash tools/build-widgets.sh "$app" "$id" UsageMeter-rs "$version" "$(uname -m)"
ditto "$app" "/Applications/UsageMeter.app"
echo "설치: /Applications/UsageMeter.app"
