#!/bin/sh
# Adds Tomacko to the menu of applications of the current user.
set -eu
cd "$(dirname "$0")"

bin="$HOME/.local/bin"
data="${XDG_DATA_HOME:-$HOME/.local/share}"
icons="$data/icons/hicolor/128x128/apps"

mkdir -p "$bin" "$icons" "$data/applications"
install -m 755 tomacko-desktop tomacko "$bin/"
install -m 644 tomacko.png "$icons/"
# With the full path, because the desktop may not search in ~/.local/bin.
sed "s|^Exec=tomacko-desktop|Exec=\"$bin/tomacko-desktop\"|" tomacko.desktop \
	>"$data/applications/tomacko.desktop"
echo "Tomacko is installed. Open it from the menu of applications."
