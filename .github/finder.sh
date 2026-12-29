S="$HOME/Library/Services"; W="$S/Send to Kindle with Tomacko.workflow"; Q="$HOME/Library/Application Support/Tomacko/queue.json"
P=/System/Library/CoreServices/pbs; B=$HOME/Documents; mkdir -p "$B"; sw_vers -productVersion
for i in 1 2 3 4 5 6; do echo "book $i" > "$B/Book ñ $i.txt"; done
titles() { python3 -c 'import json,sys; print([i["book"]["metadata"]["title"] for i in json.load(open(sys.argv[1]))])' "$Q"; }
shot() { screencapture -x s.png && sips -Z 1100 -s format jpeg -s formatOptions 45 s.png --out s.jpg >/dev/null && echo "SHOT $1 $(base64 -i s.jpg | tr -d '\n')"; }
"$HOME/Apps & more/tomacko-desktop" --install
# the command tells what it does
trace() { python3 - "$1" "$2" "$3" <<'Y'
import plistlib,sys
folder,name,full=sys.argv[1:]
p=folder+"/Contents/document.wflow"; w=plistlib.load(open(p,"rb"))
a=w["actions"][0]["action"]["ActionParameters"]
a["COMMAND_STRING"]='echo "$(date +%T) '+name+' $$ [$*]" >> /tmp/ran\n'+a["COMMAND_STRING"].replace("/dev/null","/tmp/app.log")
if full=="1":
    w["workflowMetaData"].update({"applicationBundleIDsByPath":{},"applicationPaths":[],"inputTypeIdentifier":"com.apple.Automator.fileSystemObject","outputTypeIdentifier":"com.apple.Automator.nothing","presentationMode":15,"processesInput":False,"serviceProcessesInput":False,"systemImageName":"NSActionTemplate","useAutomaticInputType":False})
plistlib.dump(w,open(p,"wb"))
i=folder+"/Contents/Info.plist"; d=plistlib.load(open(i,"rb")); d["NSServices"][0]["NSMenuItem"]["default"]=name; plistlib.dump(d,open(i,"wb"))
Y
}
cp -R "$W" "$S/Full.workflow"; trace "$W" "Send to Kindle with Tomacko" 0; trace "$S/Full.workflow" Full 1; $P -update; sleep 2
cat > s.swift <<'X'
import AppKit
let a = CommandLine.arguments
let pb = NSPasteboard(name: NSPasteboard.Name("t\(getpid())"))
if a[2] == "names" {
  pb.declareTypes([NSPasteboard.PasteboardType("NSFilenamesPboardType")], owner: nil)
  pb.setPropertyList(Array(a.dropFirst(3)), forType: NSPasteboard.PasteboardType("NSFilenamesPboardType"))
} else {
  pb.clearContents(); pb.writeObjects(a.dropFirst(3).map { NSURL(fileURLWithPath: $0) })
}
print("service", a[1], a[2], NSPerformService(a[1], pb))
RunLoop.current.run(until: Date(timeIntervalSinceNow: 5))
X
swiftc s.swift -o s; START=$(date "+%Y-%m-%d %H:%M:%S")
state() { echo "ran:"; cat /tmp/ran; echo "app:"; cat /tmp/app.log; titles; pgrep -lf "MacOS/tomacko\|more/tomacko-desktop"; }
./s "Send to Kindle with Tomacko" urls "$B/Book ñ 1.txt"; sleep 5; state; shot a
./s "Send to Kindle with Tomacko" names "$B/Book ñ 2.txt"; sleep 3; state
./s Full urls "$B/Book ñ 3.txt"; sleep 3; state
echo "== Finder"; open -R "$B/Book ñ 4.txt"; sleep 4
osascript -e 'tell application "Finder" to activate' -e 'delay 1' -e 'tell application "System Events" to tell process "Finder"' -e 'get name of every menu item of menu 1 of menu bar item 3 of menu bar 1' -e 'end tell'
osascript -e 'tell application "System Events" to tell process "Finder"' -e 'click menu bar item 2 of menu bar 1' -e 'delay 1' -e 'click menu item "Services" of menu 1 of menu bar item 2 of menu bar 1' -e 'delay 2' -e 'get name of every menu item of menu 1 of menu item "Services" of menu 1 of menu bar item 2 of menu bar 1' -e 'end tell'
shot b
osascript -e 'tell application "System Events" to tell process "Finder"' -e 'click menu item "Send to Kindle with Tomacko" of menu 1 of menu item "Services" of menu 1 of menu bar item 2 of menu bar 1' -e 'end tell'; sleep 6; state; shot c
echo "== log"; log show --start "$START" --style compact --predicate 'process CONTAINS "Workflow" OR process CONTAINS "Automator" OR process == "pbs" OR eventMessage CONTAINS "Tomacko" OR eventMessage CONTAINS "tomacko"' 2>/dev/null | cut -c1-260 | grep -v "CFPrefs\|LaunchServices: " | tail -70
exit 0
