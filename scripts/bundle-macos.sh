#!/bin/bash
# Kkaebi.app을 만든다: release 빌드 → dist/Kkaebi.app (실행 파일 kkaebi·btctl·kkaebi-settings, 아이콘, Info.plist).
# kkaebi-settings(설정 창, #1081)는 macos/settings/의 SwiftUI 소스를 swiftc로 빌드한다(Xcode 명령줄 도구 필요, Apple Silicon·macOS 14+).
#
# 사용: scripts/bundle-macos.sh [--install] [--sign "Developer ID Application: 이름 (TEAMID)"] [--notarize 프로필] [--dmg]
#   --install       ~/Applications에 복사
#   --sign 이름     Developer ID로 서명(하드닝 런타임, 타임스탬프). 없으면 하드닝 런타임으로 임시 서명(이 컴퓨터용)
#   --notarize 프로필  notarytool 키체인 프로필로 공증하고 스테이플(--sign 필요). 프로필 만들기는 docs/release-macos.md
#   --dmg           dist/Kkaebi-판.dmg도 만든다(서명·공증이 있으면 DMG도)
# 환경 변수 BT_SIGN_IDENTITY·BT_NOTARY_PROFILE로도 줄 수 있다. 비밀 값은 저장소에 두지 않는다(#88)
set -euo pipefail
cd "$(dirname "$0")/.."

INSTALL=0
DMG=0
IDENTITY="${BT_SIGN_IDENTITY:-}"
PROFILE="${BT_NOTARY_PROFILE:-}"
while [ $# -gt 0 ]; do
  case "$1" in
    --install) INSTALL=1 ;;
    --dmg) DMG=1 ;;
    --sign) IDENTITY="${2:?--sign 뒤에 서명 이름이 필요합니다}"; shift ;;
    --notarize) PROFILE="${2:?--notarize 뒤에 프로필 이름이 필요합니다}"; shift ;;
    *) echo "모르는 인자: $1" >&2; exit 2 ;;
  esac
  shift
done
if [ -n "$PROFILE" ] && [ -z "$IDENTITY" ]; then
  echo "공증(--notarize)에는 Developer ID 서명(--sign)이 필요합니다" >&2
  exit 2
fi

VERSION=$(cargo metadata --no-deps --format-version 1 | python3 -c 'import json,sys; print(json.load(sys.stdin)["packages"][0]["version"])')
cargo build --release -p bt-app -p bt-ctl

APP=dist/Kkaebi.app
rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
cp target/release/kkaebi target/release/btctl "$APP/Contents/MacOS/"
# 설정 창(#1081): 별도 .app이 아니라 같은 묶음의 실행 파일로 둔다(서명·공증 없이 안쪽 .app은 Gatekeeper가 따로 묻는다).
# 시험용 Tests/는 빌드하지 않는다(아래 glob은 이 폴더의 Swift 파일만). cargo 빌드에는 Swift를 끼우지 않는다
if ! command -v swiftc >/dev/null; then
  echo "swiftc가 없습니다: Xcode 명령줄 도구를 설치하세요(xcode-select --install). 설정 창(kkaebi-settings)을 빌드할 수 없습니다" >&2
  exit 1
fi
swiftc -O -target arm64-apple-macos14 macos/settings/*.swift -o "$APP/Contents/MacOS/kkaebi-settings"
cp assets/icon/kkaebi.icns "$APP/Contents/Resources/"
# AppleScript 사전(#634): Info.plist의 OSAScriptingDefinition이 이 파일을 가리킨다
cp assets/macos/Kkaebi.sdef "$APP/Contents/Resources/"

cat > "$APP/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key><string>Kkaebi</string>
  <key>CFBundleDisplayName</key><string>Kkaebi</string>
  <key>CFBundleIdentifier</key><string>com.dj258255.kkaebi</string>
  <key>CFBundleExecutable</key><string>kkaebi</string>
  <key>CFBundleIconFile</key><string>kkaebi</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>${VERSION}</string>
  <key>CFBundleVersion</key><string>${VERSION}</string>
  <key>LSMinimumSystemVersion</key><string>14.0</string>
  <key>LSApplicationCategoryType</key><string>public.app-category.developer-tools</string>
  <key>NSHighResolutionCapable</key><true/>
  <key>NSSupportsAutomaticGraphicsSwitching</key><true/>
  <!-- AppleScript 사전(#634). 끄려면 설정 macos-applescript = false (사전은 남고 명령이 오류를 돌려준다) -->
  <key>NSAppleScriptEnabled</key><true/>
  <key>OSAScriptingDefinition</key><string>Kkaebi.sdef</string>
  <!-- Dock 아이콘에 끌어놓기와 Finder의 "다음으로 열기"(#279). Ghostty의 Info.plist와 같은 세 유형: 스크립트, 폴더, 실행 파일 -->
  <key>CFBundleDocumentTypes</key>
  <array>
    <dict>
      <key>CFBundleTypeExtensions</key>
      <array>
        <string>command</string>
        <string>tool</string>
        <string>sh</string>
        <string>zsh</string>
        <string>csh</string>
        <string>pl</string>
      </array>
      <key>CFBundleTypeIconFile</key><string>kkaebi.icns</string>
      <key>CFBundleTypeName</key><string>Terminal scripts</string>
      <key>CFBundleTypeRole</key><string>Editor</string>
    </dict>
    <dict>
      <key>CFBundleTypeName</key><string>Folders</string>
      <key>CFBundleTypeRole</key><string>Editor</string>
      <key>LSHandlerRank</key><string>Alternate</string>
      <key>LSItemContentTypes</key>
      <array>
        <string>public.directory</string>
      </array>
    </dict>
    <dict>
      <key>CFBundleTypeRole</key><string>Shell</string>
      <key>LSItemContentTypes</key>
      <array>
        <string>public.unix-executable</string>
      </array>
    </dict>
  </array>
  <!-- Finder 서비스(#631): 폴더나 경로를 골라 "New Kkaebi Tab Here"·"New Kkaebi Window Here". Ghostty의 NSServices와 같은 구조(NSMessage는 openTab·openWindow) -->
  <key>NSServices</key>
  <array>
    <dict>
      <key>NSMenuItem</key>
      <dict><key>default</key><string>New Kkaebi Tab Here</string></dict>
      <key>NSMessage</key><string>openTab</string>
      <key>NSRequiredContext</key>
      <dict><key>NSTextContent</key><string>FilePath</string></dict>
      <key>NSSendTypes</key>
      <array>
        <string>NSFilenamesPboardType</string>
        <string>public.plain-text</string>
      </array>
    </dict>
    <dict>
      <key>NSMenuItem</key>
      <dict><key>default</key><string>New Kkaebi Window Here</string></dict>
      <key>NSMessage</key><string>openWindow</string>
      <key>NSRequiredContext</key>
      <dict><key>NSTextContent</key><string>FilePath</string></dict>
      <key>NSSendTypes</key>
      <array>
        <string>NSFilenamesPboardType</string>
        <string>public.plain-text</string>
      </array>
    </dict>
  </array>
</dict>
</plist>
PLIST

ENT=scripts/kkaebi.entitlements
if [ -n "$IDENTITY" ]; then
  # 안쪽 실행 파일부터, 하드닝 런타임과 타임스탬프로(공증 조건)
  SIGN=(codesign --force --options runtime --timestamp --entitlements "$ENT" --sign "$IDENTITY")
else
  # 계정 없이: 하드닝 런타임 임시 서명(이 컴퓨터에서만 뜬다, 타임스탬프 없음)
  SIGN=(codesign --force --options runtime --entitlements "$ENT" --sign -)
fi
"${SIGN[@]}" "$APP/Contents/MacOS/btctl" >/dev/null
"${SIGN[@]}" "$APP/Contents/MacOS/kkaebi-settings" >/dev/null
"${SIGN[@]}" "$APP" >/dev/null
codesign --verify --strict --verbose=2 "$APP" 2>&1 | tail -1
echo "만들었습니다: $APP ($VERSION, 서명: ${IDENTITY:-임시})"

if [ -n "$PROFILE" ]; then
  ZIP=dist/Kkaebi-$VERSION.zip
  ditto -c -k --keepParent "$APP" "$ZIP"
  echo "공증에 냅니다(몇 분 걸릴 수 있습니다): $ZIP"
  xcrun notarytool submit "$ZIP" --keychain-profile "$PROFILE" --wait
  xcrun stapler staple "$APP"
  spctl --assess --type execute --verbose=2 "$APP"
  rm -f "$ZIP"
fi

if [ "$DMG" = 1 ]; then
  OUT=dist/Kkaebi-$VERSION.dmg
  rm -f "$OUT"
  hdiutil create -volname Kkaebi -srcfolder "$APP" -ov -format UDZO "$OUT" >/dev/null
  if [ -n "$IDENTITY" ]; then
    codesign --force --timestamp --sign "$IDENTITY" "$OUT"
  fi
  if [ -n "$PROFILE" ]; then
    xcrun notarytool submit "$OUT" --keychain-profile "$PROFILE" --wait
    xcrun stapler staple "$OUT"
  fi
  echo "DMG: $OUT"
fi

if [ "$INSTALL" = 1 ]; then
  mkdir -p "$HOME/Applications"
  rm -rf "$HOME/Applications/Kkaebi.app"
  cp -R "$APP" "$HOME/Applications/"
  echo "설치했습니다: $HOME/Applications/Kkaebi.app"
fi
