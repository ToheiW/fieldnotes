#!/usr/bin/env bash
set -euo pipefail

# FieldNotes macOS Installer
# Builds and installs:
#   1. FieldNotes.app  -> /Applications/FieldNotes.app (or ~/Applications with --user)
#   2. fieldnotes-mcp  -> ~/.local/bin/fieldnotes-mcp

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
APP_NAME="FieldNotes"
BUNDLE_ID="com.fieldnotes.app"
APPS_DIR="/Applications"
BIN_DIR="${HOME}/.local/bin"
SKIP_BUILD=0
UNINSTALL=0

usage() {
    cat <<EOF
Usage: ./install.sh [OPTIONS]

Build and install FieldNotes.app and fieldnotes-mcp on macOS.

Options:
  --user             Install FieldNotes.app into ~/Applications instead of /Applications
  --apps-dir <dir>   Custom Applications directory (default: /Applications)
  --bin-dir <dir>    Custom binary directory for fieldnotes-mcp (default: ~/.local/bin)
  --skip-build       Skip 'cargo build --release' and use existing target/release binaries
  --uninstall        Remove FieldNotes.app and fieldnotes-mcp (keeps your database)
  -h, --help         Show this help message
EOF
}

while [[ $# -gt 0 ]]; do
    case "$1" in
        --user)
            APPS_DIR="${HOME}/Applications"
            shift
            ;;
        --apps-dir)
            [[ $# -ge 2 ]] || { echo "Error: --apps-dir requires a path" >&2; exit 1; }
            APPS_DIR="$2"
            shift 2
            ;;
        --bin-dir)
            [[ $# -ge 2 ]] || { echo "Error: --bin-dir requires a path" >&2; exit 1; }
            BIN_DIR="$2"
            shift 2
            ;;
        --skip-build)
            SKIP_BUILD=1
            shift
            ;;
        --uninstall)
            UNINSTALL=1
            shift
            ;;
        -h|--help)
            usage
            exit 0
            ;;
        *)
            echo "Error: unknown option '$1'" >&2
            usage >&2
            exit 1
            ;;
    esac
done

APP_PATH="${APPS_DIR}/${APP_NAME}.app"
MCP_INSTALL_PATH="${BIN_DIR}/fieldnotes-mcp"

if [[ "$(uname -s)" != "Darwin" ]]; then
    echo "Error: FieldNotes installer currently supports macOS only." >&2
    exit 1
fi

if [[ "${UNINSTALL}" -eq 1 ]]; then
    echo "Uninstalling ${APP_NAME}..."
    if [[ -d "${APP_PATH}" ]]; then
        rm -rf "${APP_PATH}"
        echo "  Removed ${APP_PATH}"
    else
        echo "  Not found: ${APP_PATH}"
    fi
    if [[ -f "${MCP_INSTALL_PATH}" ]]; then
        rm -f "${MCP_INSTALL_PATH}"
        echo "  Removed ${MCP_INSTALL_PATH}"
    else
        echo "  Not found: ${MCP_INSTALL_PATH}"
    fi
    echo "Done. Your SQLite database in ~/Library/Application Support/FieldNotes/ was left untouched."
    exit 0
fi

if ! command -v cargo >/dev/null 2>&1; then
    echo "Error: cargo not found. Install Rust via https://rustup.rs first." >&2
    exit 1
fi

# Fall back to ~/Applications if default /Applications isn't writable
if [[ "${APPS_DIR}" == "/Applications" && ! -w "/Applications" ]]; then
    echo "Note: /Applications is not writable; installing to ${HOME}/Applications instead."
    APPS_DIR="${HOME}/Applications"
    APP_PATH="${APPS_DIR}/${APP_NAME}.app"
fi

# Read workspace version from Cargo.toml
VERSION="$(awk -F'"' '/^version[[:space:]]*=[[:space:]]*"/ { print $2; exit }' "${SCRIPT_DIR}/Cargo.toml")"
VERSION="${VERSION:-0.1.0}"

# Build release binaries
if [[ "${SKIP_BUILD}" -eq 0 ]]; then
    echo "==> Building ${APP_NAME} v${VERSION} (release)..."
    cargo build --manifest-path "${SCRIPT_DIR}/Cargo.toml" --release -p fieldnotes-app -p fieldnotes-mcp
else
    echo "==> Skipping cargo build (--skip-build)"
fi

APP_BIN="${SCRIPT_DIR}/target/release/fieldnotes-app"
MCP_BIN="${SCRIPT_DIR}/target/release/fieldnotes-mcp"

if [[ ! -x "${APP_BIN}" ]]; then
    echo "Error: missing binary ${APP_BIN}" >&2
    exit 1
fi
if [[ ! -x "${MCP_BIN}" ]]; then
    echo "Error: missing binary ${MCP_BIN}" >&2
    exit 1
fi

# Ensure AppIcon.icns exists (build from AppIcon.png if needed)
ICNS_PATH="${SCRIPT_DIR}/assets/AppIcon.icns"
PNG_PATH="${SCRIPT_DIR}/assets/AppIcon.png"
if [[ ! -f "${ICNS_PATH}" ]]; then
    if [[ -f "${PNG_PATH}" ]] && command -v sips >/dev/null 2>&1 && command -v iconutil >/dev/null 2>&1; then
        echo "==> Generating assets/AppIcon.icns from assets/AppIcon.png..."
        TMP_ICONSET="$(mktemp -d)/AppIcon.iconset"
        mkdir -p "${TMP_ICONSET}"
        sips -z 16 16     "${PNG_PATH}" --out "${TMP_ICONSET}/icon_16x16.png"      >/dev/null
        sips -z 32 32     "${PNG_PATH}" --out "${TMP_ICONSET}/icon_16x16@2x.png"   >/dev/null
        sips -z 32 32     "${PNG_PATH}" --out "${TMP_ICONSET}/icon_32x32.png"      >/dev/null
        sips -z 64 64     "${PNG_PATH}" --out "${TMP_ICONSET}/icon_32x32@2x.png"   >/dev/null
        sips -z 128 128   "${PNG_PATH}" --out "${TMP_ICONSET}/icon_128x128.png"    >/dev/null
        sips -z 256 256   "${PNG_PATH}" --out "${TMP_ICONSET}/icon_128x128@2x.png" >/dev/null
        sips -z 256 256   "${PNG_PATH}" --out "${TMP_ICONSET}/icon_256x256.png"    >/dev/null
        sips -z 512 512   "${PNG_PATH}" --out "${TMP_ICONSET}/icon_256x256@2x.png" >/dev/null
        sips -z 512 512   "${PNG_PATH}" --out "${TMP_ICONSET}/icon_512x512.png"    >/dev/null
        cp "${PNG_PATH}"                      "${TMP_ICONSET}/icon_512x512@2x.png"
        iconutil -c icns "${TMP_ICONSET}" -o "${ICNS_PATH}"
        rm -rf "$(dirname "${TMP_ICONSET}")"
    else
        echo "Warning: assets/AppIcon.icns not found; bundle will use default macOS icon." >&2
    fi
fi

# Assemble .app bundle in a temporary staging dir
STAGE_DIR="$(mktemp -d)"
trap 'rm -rf "${STAGE_DIR}"' EXIT

STAGE_APP="${STAGE_DIR}/${APP_NAME}.app"
mkdir -p "${STAGE_APP}/Contents/MacOS" "${STAGE_APP}/Contents/Resources"

install -m 755 "${APP_BIN}" "${STAGE_APP}/Contents/MacOS/fieldnotes-app"

if [[ -f "${ICNS_PATH}" ]]; then
    cp "${ICNS_PATH}" "${STAGE_APP}/Contents/Resources/AppIcon.icns"
fi

cat > "${STAGE_APP}/Contents/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleName</key>
    <string>${APP_NAME}</string>
    <key>CFBundleDisplayName</key>
    <string>${APP_NAME}</string>
    <key>CFBundleIdentifier</key>
    <string>${BUNDLE_ID}</string>
    <key>CFBundleVersion</key>
    <string>${VERSION}</string>
    <key>CFBundleShortVersionString</key>
    <string>${VERSION}</string>
    <key>CFBundleExecutable</key>
    <string>fieldnotes-app</string>
    <key>CFBundleIconFile</key>
    <string>AppIcon</string>
    <key>CFBundlePackageType</key>
    <string>APPL</string>
    <key>CFBundleInfoDictionaryVersion</key>
    <string>6.0</string>
    <key>LSApplicationCategoryType</key>
    <string>public.app-category.education</string>
    <key>LSMinimumSystemVersion</key>
    <string>13.0</string>
    <key>NSHighResolutionCapable</key>
    <true/>
    <key>NSSupportsAutomaticGraphicsSwitching</key>
    <true/>
</dict>
</plist>
EOF

# Ad-hoc code sign so macOS LaunchServices & Gatekeeper treat the bundle cleanly
if command -v codesign >/dev/null 2>&1; then
    codesign --force --deep --sign - "${STAGE_APP}" >/dev/null 2>&1 || true
fi

# Install FieldNotes.app
echo "==> Installing ${APP_NAME}.app to ${APP_PATH}..."
mkdir -p "${APPS_DIR}"
rm -rf "${APP_PATH}"
mv "${STAGE_APP}" "${APP_PATH}"
touch "${APP_PATH}"

# Refresh LaunchServices cache so Finder/Spotlight pick up the new icon
LSREGISTER="/System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister"
if [[ -x "${LSREGISTER}" ]]; then
    "${LSREGISTER}" -f "${APP_PATH}" >/dev/null 2>&1 || true
fi

# Install fieldnotes-mcp CLI/MCP server
echo "==> Installing fieldnotes-mcp to ${MCP_INSTALL_PATH}..."
mkdir -p "${BIN_DIR}"
install -m 755 "${MCP_BIN}" "${MCP_INSTALL_PATH}"

echo ""
echo "${APP_NAME} v${VERSION} installed successfully!"
echo "  App:      ${APP_PATH}"
echo "  MCP:      ${MCP_INSTALL_PATH}"
echo "  Database: ~/Library/Application Support/FieldNotes/fieldnotes.db"
echo ""
echo "Launch with:  open -a ${APP_NAME}"

case ":${PATH}:" in
    *":${BIN_DIR}:"*) ;;
    *)
        echo ""
        echo "Note: ${BIN_DIR} is not in your PATH. Add this to ~/.zshrc if you want to run 'fieldnotes-mcp' directly:"
        echo "  export PATH=\"${BIN_DIR}:\$PATH\""
        ;;
esac

cat <<EOF

MCP client configuration snippet:
  {
    "mcpServers": {
      "fieldnotes": {
        "command": "${MCP_INSTALL_PATH}"
      }
    }
  }
EOF
