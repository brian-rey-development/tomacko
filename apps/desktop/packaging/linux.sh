#!/bin/sh
# Builds target/release/tomacko-linux.tar.gz, which install.sh installs for the
# current user.
set -eu
cd "$(dirname "$0")/../../.."

cargo build --release --locked -p tomacko-desktop -p tomacko-cli

folder=target/release/tomacko-linux
rm -rf "$folder"
mkdir -p "$folder"
cp target/release/tomacko-desktop target/release/tomacko \
	apps/desktop/assets/tomacko.desktop apps/desktop/packaging/install.sh "$folder/"
cp apps/desktop/assets/icon.png "$folder/tomacko.png"
tar -czf "$folder.tar.gz" -C target/release tomacko-linux
echo "$folder.tar.gz"
