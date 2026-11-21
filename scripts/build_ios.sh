#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
[[ "$(uname -s)" == Darwin ]] || { echo 'Xcode and Apple SDKs require macOS'; exit 1; }
xcode-select -p
xcrun --sdk iphoneos --show-sdk-path
export IPHONEOS_DEPLOYMENT_TARGET=17.0
command -v xcodegen >/dev/null || { echo 'Install XcodeGen: brew install xcodegen'; exit 1; }
rustup target add aarch64-apple-ios
cargo build --locked -p ubuzima-ios --release --target aarch64-apple-ios
(cd apps/ios && xcodegen generate)
if [[ ${1:-} == --unsigned ]]; then
 xcodebuild -project apps/ios/UbuzimaAI.xcodeproj -scheme UbuzimaAI -sdk iphoneos -configuration Release CODE_SIGNING_ALLOWED=NO build
else
 open apps/ios/UbuzimaAI.xcodeproj
fi
