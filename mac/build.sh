#!/bin/sh
# sh mac/build.sh [fast] : makes dist/Levi.app and dist/Levi.dmg. Run it on a Mac.
# "fast" builds only for this Mac's own chip, for trying things out.
set -e
cd "$(dirname "$0")/.."
export MACOSX_DEPLOYMENT_TARGET=11.0
A=dist/Levi.app
rm -rf "$A" dist/Levi.dmg dist/dmg
mkdir -p "$A/Contents/MacOS" "$A/Contents/Resources" dist/dmg dist/levi.iconset
if [ "$1" = fast ]; then
  cargo build --profile fast $LEVI_FEATURES
  cp target/fast/Levi "$A/Contents/MacOS/Levi"
else
  cargo build --release --target aarch64-apple-darwin
  cargo build --release --target x86_64-apple-darwin
  lipo -create -output "$A/Contents/MacOS/Levi" target/aarch64-apple-darwin/release/Levi target/x86_64-apple-darwin/release/Levi
fi
for s in 16 32 128 256 512; do
  sips -z $s $s mac/icon.png --out dist/levi.iconset/icon_${s}x$s.png >/dev/null
  sips -z $((s*2)) $((s*2)) mac/icon.png --out dist/levi.iconset/icon_${s}x$s@2x.png >/dev/null
done
iconutil -c icns -o "$A/Contents/Resources/Levi.icns" dist/levi.iconset
rm -r dist/levi.iconset
cp mac/Info.plist "$A/Contents/Info.plist"
# signed by nobody in particular: Apple's chips won't run anything with no signature at all
codesign --force --sign - "$A"
codesign --verify --strict "$A"
cp -R "$A" dist/dmg/
ln -s /Applications dist/dmg/Applications
hdiutil create -quiet -volname Levi -srcfolder dist/dmg -ov -format UDZO dist/Levi.dmg
rm -r dist/dmg
ls -l dist
