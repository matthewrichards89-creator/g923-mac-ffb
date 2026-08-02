#!/bin/zsh

set -u

REPO="$HOME/Desktop/g923-mac-ffb"
DAEMON="$REPO/target/release/g923-daemon"
SOURCE_PLUGIN="$REPO/plugin/g923_telemetry.dylib"
SOURCE_CONFIG="$REPO/g923.toml"
CONFIG_DIR="$HOME/.config/g923"
CONFIG_FILE="$CONFIG_DIR/g923.toml"
ETS2_PLUGIN_DIR="$HOME/Library/Application Support/Steam/steamapps/common/Euro Truck Simulator 2/Euro Truck Simulator 2.app/Contents/MacOS/plugins"
INSTALLED_PLUGIN="$ETS2_PLUGIN_DIR/g923_telemetry.dylib"
STEAM_URL="steam://rungameid/227300"

fail() {
    echo "ERROR: $1"
    read "?Press Return to close this window..."
    exit 1
}

[[ -x "$DAEMON" ]] || fail "Build the release daemon first: cargo build --release --bin g923-daemon"
[[ -f "$SOURCE_PLUGIN" ]] || fail "Telemetry plugin not found at: $SOURCE_PLUGIN"
[[ -f "$SOURCE_CONFIG" ]] || fail "Configuration file not found at: $SOURCE_CONFIG"

mkdir -p "$CONFIG_DIR" || fail "Could not create the configuration folder."
if [[ ! -f "$CONFIG_FILE" ]]; then
    cp "$SOURCE_CONFIG" "$CONFIG_FILE" || fail "Could not install the configuration file."
fi

mkdir -p "$ETS2_PLUGIN_DIR" || fail "Could not create the ETS2 plugins folder."
if [[ ! -f "$INSTALLED_PLUGIN" ]] || ! cmp -s "$SOURCE_PLUGIN" "$INSTALLED_PLUGIN"; then
    cp "$SOURCE_PLUGIN" "$INSTALLED_PLUGIN" || fail "Could not install the telemetry plugin."
fi

pkill -f "$DAEMON" >/dev/null 2>&1 || true
echo "Starting Euro Truck Simulator 2 through Steam..."
open "$STEAM_URL" || fail "Steam could not be opened."

GAME_PID=""
for _ in {1..180}; do
    GAME_PID=$(pgrep -f "Euro Truck Simulator 2.app/Contents/MacOS|/eurotrucks2([[:space:]]|$)" | head -n 1)
    [[ -n "$GAME_PID" ]] && break
    sleep 1
done
[[ -n "$GAME_PID" ]] || fail "ETS2 was not detected after three minutes."

echo "ETS2 detected. Waiting before opening the wheel..."
sleep 8
cd "$REPO" || fail "Could not enter the project folder."
"$DAEMON" &
DAEMON_PID=$!

cleanup() {
    if kill -0 "$DAEMON_PID" >/dev/null 2>&1; then
        kill "$DAEMON_PID" >/dev/null 2>&1 || true
        wait "$DAEMON_PID" 2>/dev/null || true
    fi
}
trap cleanup EXIT INT TERM

while kill -0 "$GAME_PID" >/dev/null 2>&1; do
    kill -0 "$DAEMON_PID" >/dev/null 2>&1 || break
    sleep 2
done

cleanup
