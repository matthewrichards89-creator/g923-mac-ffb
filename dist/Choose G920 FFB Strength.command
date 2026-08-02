#!/bin/zsh

set -u

SCRIPT_DIR="$(cd -- "$(dirname -- "$0")" && pwd)"
REPO="$(cd -- "$SCRIPT_DIR/.." && pwd)"
CONFIG_DIR="$HOME/.config/g923"
CONFIG_FILE="$CONFIG_DIR/g923.toml"
GENTLE="$REPO/g923.toml"
STRONG="$REPO/profiles/g920-strong.toml"

mkdir -p "$CONFIG_DIR" || exit 1

clear
echo "Choose G920 force-feedback strength"
echo
echo "1) Conservative (recommended for first use)"
echo "2) Strong (hardware-tested; secure the wheel first)"
echo
read "choice?Type 1 or 2, then press Return: "

if [[ -f "$CONFIG_FILE" ]]; then
    cp "$CONFIG_FILE" "$CONFIG_FILE.backup" || exit 1
fi

case "$choice" in
    1)
        cp "$GENTLE" "$CONFIG_FILE" || exit 1
        echo "Conservative profile selected."
        ;;
    2)
        echo
        echo "WARNING: The strong profile can produce sudden wheel movement."
        read "confirm?Type STRONG to confirm: "
        [[ "$confirm" == "STRONG" ]] || { echo "Cancelled."; exit 0; }
        cp "$STRONG" "$CONFIG_FILE" || exit 1
        echo "Strong profile selected."
        ;;
    *)
        echo "Nothing changed. Please run this again and choose 1 or 2."
        exit 1
        ;;
esac

echo "The daemon will reload the profile within about five seconds."
read "?Press Return to close this window..."
