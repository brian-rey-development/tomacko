W="$HOME/Library/Services/Send to Kindle with Tomacko.workflow"; B=$HOME/Documents; mkdir -p "$B"; Q="$HOME/Library/Application Support/Tomacko/queue.json"
for i in 1 2 3; do echo "book $i" > "$B/Book $i.txt"; done
shot() { screencapture -x s.png && sips -Z 1100 -s format jpeg -s formatOptions 45 s.png --out s.jpg >/dev/null && echo "SHOT $1 $(base64 -i s.jpg | tr -d '\n')"; }
"$HOME/Apps & more/tomacko-desktop" --install; sleep 3
cat > r.swift <<'X'
import AppKit
let app = AXUIElementCreateApplication(NSRunningApplication.runningApplications(withBundleIdentifier: "com.apple.finder")[0].processIdentifier)
func attr(_ e: AXUIElement, _ n: String) -> AnyObject? { var v: AnyObject?; AXUIElementCopyAttributeValue(e, n as CFString, &v); return v }
func find(_ e: AXUIElement, _ name: String, _ d: Int = 0) -> AXUIElement? {
  let texts = [attr(e, "AXTitle"), attr(e, "AXFilename"), attr(e, "AXValue"), attr(e, "AXDescription")].compactMap { $0 as? String }
  if texts.contains(name), attr(e, "AXRole") as? String != "AXWindow" { return e }
  if d > 14 { return nil }
  for c in (attr(e, "AXChildren") as? [AXUIElement]) ?? [] { if let f = find(c, name, d + 1) { return f } }
  return nil
}
func center(_ e: AXUIElement) -> CGPoint { var p = CGPoint.zero, s = CGSize.zero
  AXValueGetValue(attr(e, "AXPosition") as! AXValue, .cgPoint, &p); AXValueGetValue(attr(e, "AXSize") as! AXValue, .cgSize, &s)
  return CGPoint(x: p.x + s.width / 2, y: p.y + s.height / 2) }
func post(_ t: CGEventType, _ p: CGPoint, _ b: CGMouseButton) { CGEvent(mouseEventSource: nil, mouseType: t, mouseCursorPosition: p, mouseButton: b)!.post(tap: .cghidEventTap); usleep(200000) }
let a = CommandLine.arguments
guard let e = a[1] == "key" ? app : find(app, a[2]) else { print("not found", a[2]); exit(1) }
if a[1] == "key" { for _ in 0..<3 { for d in [true, false] { CGEvent(keyboardEventSource: nil, virtualKey: 53, keyDown: d)!.post(tap: .cghidEventTap); usleep(100000) } }; exit(0) }
if a[1] == "list" { func dump(_ e: AXUIElement, _ d: Int) { if let t = attr(e, "AXTitle") as? String, !t.isEmpty { print(String(repeating: "  ", count: d) + t) }; for c in (attr(e, "AXChildren") as? [AXUIElement]) ?? [] { dump(c, d + 1) } }; dump(e, 1); exit(0) }
let p = center(e); print(a[1], a[2], p); post(.mouseMoved, p, .left)
if a[1] == "right" { post(.rightMouseDown, p, .right); post(.rightMouseUp, p, .right) }
if a[1] == "click" { post(.leftMouseDown, p, .left); post(.leftMouseUp, p, .left) }
X
swiftc r.swift -o r 2>&1 | grep error
S="$HOME/Library/Services"; P=/System/Library/CoreServices/pbs; sw_vers -productVersion
look() { echo "=== $1"; open -R "$B/Book 1.txt"; sleep 3; ./r right "Book 1.txt"; sleep 2; ./r move "Quick Actions"; sleep 2; ./r list "Quick Actions"; shot "$2"; ./r key x; sleep 1; }
variant() { python3 - "$W" "$S/$1.workflow" "$1" "$2" <<'Y'
import plistlib,sys,os,shutil
src,dst,name,kind=sys.argv[1:]
shutil.copytree(src,dst); p=dst+"/Contents/document.wflow"; w=plistlib.load(open(p,"rb")); m=w["workflowMetaData"]
if "M" in kind: m.update({"applicationBundleIDsByPath":{},"applicationPaths":[],"inputTypeIdentifier":"com.apple.Automator.fileSystemObject","outputTypeIdentifier":"com.apple.Automator.nothing","presentationMode":15,"processesInput":False,"serviceProcessesInput":False,"systemImageName":"NSActionTemplate","useAutomaticInputType":False,"serviceApplicationBundleID":"com.apple.finder","serviceApplicationPath":"/System/Library/CoreServices/Finder.app"})
plistlib.dump(w,open(p,"wb")); i=dst+"/Contents/Info.plist"; d=plistlib.load(open(i,"rb")); s=d["NSServices"][0]; s["NSMenuItem"]["default"]=name
if "I" in kind: d.update({"CFBundleIdentifier":"test."+name,"CFBundleName":name,"CFBundleShortVersionString":"1.0"})
plistlib.dump(d,open(i,"wb"))
Y
}
T="<true/>"
status() { defaults write pbs NSServicesStatus -dict-add "\"(null) - $1 - runWorkflowAsService\"" "<dict><key>presentation_modes</key><dict><key>ContextMenu</key>$T<key>FinderPreview</key>$T<key>ServicesMenu</key>$T<key>TouchBar</key>$T</dict></dict>"; }
active() { defaults write pbs FinderActive -dict-add "\"SERVICE-(null) - $1 - runWorkflowAsService\"" -bool true; }
N="Send to Kindle with Tomacko"
variant Active ""; variant Neither ""; $P -update; sleep 3
status "$N"; active Active; $P -update; sleep 4
look "status or active" a
killall Finder; sleep 5; look "after Finder starts again" b
defaults read pbs | grep -A12 "SERVICE\|NSServicesStatus"
echo "== click"; open -R "$B/Book 1.txt"; sleep 3; ./r right "Book 1.txt"; sleep 2; ./r move "Quick Actions"; sleep 2; ./r click "$N"; sleep 8; shot c
python3 -c 'import json,sys; print([i["book"]["metadata"]["title"] for i in json.load(open(sys.argv[1]))])' "$Q"
exit 0
