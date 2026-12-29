W="$HOME/Library/Services/Send to Kindle with Tomacko.workflow"; Q="$HOME/Library/Application Support/Tomacko/queue.json"
B=$HOME/Documents; mkdir -p "$B"; sw_vers -productVersion
for i in 1 2 3 4; do echo "book $i" > "$B/Book ñ $i.txt"; done
titles() { python3 -c 'import json,sys; print([i["book"]["metadata"]["title"] for i in json.load(open(sys.argv[1]))])' "$Q"; }
shot() { screencapture -x s.png && sips -Z 1100 -s format jpeg -s formatOptions 45 s.png --out s.jpg >/dev/null && echo "SHOT $1 $(base64 -i s.jpg | tr -d '\n')"; }
state() { titles; echo "instances: $(pgrep -f 'more/tomacko-desktop' | wc -l)"; }
menu() { osascript -e 'tell application "Finder" to activate' -e 'delay 1' -e 'tell application "System Events" to tell process "Finder"' -e 'click menu bar item 2 of menu bar 1' -e 'delay 1' -e 'click menu item "Services" of menu 1 of menu bar item 2 of menu bar 1' -e 'delay 2' -e 'click menu item "Send to Kindle with Tomacko" of menu 1 of menu item "Services" of menu 1 of menu bar item 2 of menu bar 1' -e 'end tell' >/dev/null; sleep 6; }
"$HOME/Apps & more/tomacko-desktop" --install; sleep 3; plutil -lint "$W/Contents/"*
echo "== closed"; open -R "$B/Book ñ 1.txt"; sleep 4; menu; state; shot a
echo "== open"; open -R "$B/Book ñ 2.txt"; sleep 2; menu; state
echo "== two files"; osascript -e "tell application \"Finder\" to select {POSIX file \"$B/Book ñ 3.txt\" as alias, POSIX file \"$B/Book ñ 4.txt\" as alias}" >/dev/null; menu; state
sleep 35; echo "== later"; state; pgrep -lf WorkflowServiceRunner; shot b
exit 0
