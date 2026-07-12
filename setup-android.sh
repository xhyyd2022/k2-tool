#!/bin/bash
# Android SDK + NDK 安装脚本 (用于 Tauri Android 编译)
# 用法: ./setup-android.sh [proxy_url]
# 示例: ./setup-android.sh http://192.168.100.11:32805

set -e

ANDROID_HOME="${ANDROID_HOME:-$HOME/android-sdk}"
NDK_VERSION="27.0.12077973"
CMDTOOLS_VERSION="11076708"
PROXY="${1:-}"

echo "========================================"
echo "  Android SDK Installer for K2 Tool"
echo "========================================"
echo "Path: $ANDROID_HOME"
[ -n "$PROXY" ] && echo "Proxy: $PROXY"
echo ""

mkdir -p "$ANDROID_HOME/cmdline-tools"

download() {
  if [ -n "$PROXY" ]; then
    curl -L --proxy "$PROXY" -o "$2" "$1"
  else
    curl -L -o "$2" "$1"
  fi
}

# 1. cmdline-tools
echo "[1/5] Downloading cmdline-tools..."
if [ ! -f "$ANDROID_HOME/cmdline-tools/latest/bin/sdkmanager" ]; then
  download "https://dl.google.com/android/repository/commandlinetools-linux-${CMDTOOLS_VERSION}_latest.zip" /tmp/cmdtools.zip
  unzip -qo /tmp/cmdtools.zip -d "$ANDROID_HOME/cmdline-tools"
  mv "$ANDROID_HOME/cmdline-tools/cmdline-tools" "$ANDROID_HOME/cmdline-tools/latest"
  rm -f /tmp/cmdtools.zip
fi
echo "  OK"

# 2. Accept licenses
echo "[2/5] Accepting licenses..."
yes | "$ANDROID_HOME/cmdline-tools/latest/bin/sdkmanager" --licenses > /dev/null 2>&1 || true
echo "  OK"

# 3. SDK components
echo "[3/5] Installing SDK components..."
"$ANDROID_HOME/cmdline-tools/latest/bin/sdkmanager" \
  "platform-tools" \
  "platforms;android-35" \
  "build-tools;35.0.0" \
  "ndk;${NDK_VERSION}"
echo "  OK"

# 4. Environment
echo "[4/5] Setting environment..."
ENV_FILE="/etc/profile.d/android-sdk.sh"
cat > "$ENV_FILE" << EOF
export ANDROID_HOME="$ANDROID_HOME"
export NDK_HOME="$ANDROID_HOME/ndk/${NDK_VERSION}"
export PATH="\$PATH:\$ANDROID_HOME/cmdline-tools/latest/bin"
export PATH="\$PATH:\$ANDROID_HOME/platform-tools"
EOF
chmod +x "$ENV_FILE"
source "$ENV_FILE"
echo "  OK"

# 5. Rust targets
echo "[5/5] Installing Rust Android targets..."
rustup target add aarch64-linux-android armv7-linux-androideabi i686-linux-android x86_64-linux-android
echo "  OK"

echo ""
echo "========================================"
echo "  Done! Run: source $ENV_FILE"
echo "========================================"
