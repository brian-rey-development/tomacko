W="$HOME/Library/Services/Send to Kindle with Tomacko.workflow"; Q="$HOME/Library/Application Support/Tomacko/queue.json"
P=/System/Library/CoreServices/pbs; B=$HOME/Documents; mkdir -p "$B"
for i in 1 2 3 4; do echo "book $i" > "$B/Book ñ $i.txt"; done
titles() { python3 -c 'import json,sys; print([i["book"]["metadata"]["title"] for i in json.load(open(sys.argv[1]))])' "$Q"; }
echo "== before"; $P -dump_pboard 2>&1 | grep -c Tomacko
"$HOME/Apps & more/tomacko-desktop" --install; echo "install $?"
plutil -lint "$W/Contents/Info.plist" "$W/Contents/document.wflow"
echo "== registered"; $P -dump_pboard 2>&1 | grep -B12 -A12 Tomacko | head -60
echo "== automator, cold start"; time automator -i "$B/Book ñ 1.txt" "$W"; sleep 6; pgrep -lf "tomacko-desktop"; titles
screencapture -x shots/1.png
cat > s.swift <<'S'
import AppKit
let pb = NSPasteboard(name: NSPasteboard.Name("t"))
pb.clearContents()
pb.writeObjects(CommandLine.arguments.dropFirst().map { NSURL(fileURLWithPath: $0) })
print("service", NSPerformService("Send to Kindle with Tomacko", pb))
S
swiftc s.swift -o s
echo "== service, already open"; ./s "$B/Book ñ 2.txt" "$B/Book ñ 3.txt"; sleep 5; titles; pgrep -f "tomacko-desktop" | wc -l
pkill -f tomacko-desktop; sleep 1
echo "== service, cold start"; ./s "$B/Book ñ 4.txt"; sleep 8; titles; pgrep -lf "tomacko-desktop"; ps -axo pid,ppid,pgid,command | grep -i "tomacko-deskto[p]\|WorkflowServiceRunne[r]"
sleep 40; echo "alive after the action ended:"; pgrep -f "tomacko-desktop" | wc -l
open "$B"; sleep 3; screencapture -x shots/2.png
exit 0
