#!/bin/bash
# 시험판: 정식판과 다른 이름과 자료 폴더(UsageMeter-rs)로 이 맥의 응용 프로그램 폴더에 설치한다. 앱은 실행하지 않는다.
set -euo pipefail
cd "$(dirname "$0")/.."
export PATH="/opt/homebrew/opt/rustup/bin:$HOME/.cargo/bin:$PATH"
id="com.usagemeter.app.rs-dev"
version="$(sed -n '/^\[workspace.package\]/,/^\[/s/^version = "\([^"]*\)"/\1/p' Cargo.toml)"
(cd crates/um-app/ui-src && npm run build)
cargo build --release -q -p um-app
app="target/dev/UsageMeter 시험판.app"
rm -rf "$app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp target/release/usagemeter "$app/Contents/MacOS/"
cp crates/um-app/icons/icon.icns "$app/Contents/Resources/"
cp crates/um-app/Info.plist "$app/Contents/Info.plist"
for kv in CFBundleIdentifier="$id" CFBundleExecutable=usagemeter CFBundlePackageType=APPL CFBundleName="UsageMeter 시험판" CFBundleIconFile=icon.icns \
  CFBundleShortVersionString="$version" CFBundleVersion="$version" LSMinimumSystemVersion=14.0; do
  plutil -replace "${kv%%=*}" -string "${kv#*=}" "$app/Contents/Info.plist"
done
plutil -replace NSHighResolutionCapable -bool true "$app/Contents/Info.plist"
bash tools/build-widgets.sh "$app" "$id" UsageMeter-rs "$version" "$(uname -m)"
ditto "$app" "/Applications/UsageMeter 시험판.app"
echo "설치: /Applications/UsageMeter 시험판.app"
