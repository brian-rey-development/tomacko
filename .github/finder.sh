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
guard let e = find(app, a[2]) else { print("not found", a[2]); exit(1) }
let p = center(e); print(a[1], a[2], p); post(.mouseMoved, p, .left)
if a[1] == "right" { post(.rightMouseDown, p, .right); post(.rightMouseUp, p, .right) }
if a[1] == "click" { post(.leftMouseDown, p, .left); post(.leftMouseUp, p, .left) }
X
swiftc r.swift -o r 2>&1 | grep error
open -R "$B/Book 1.txt"; sleep 4; ./r right "Book 1.txt"; sleep 2; shot a
./r move "Quick Actions"; sleep 2; shot b
./r click "Send to Kindle with Tomacko"; sleep 7; shot c
python3 -c 'import json,sys; print([i["book"]["metadata"]["title"] for i in json.load(open(sys.argv[1]))])' "$Q"
exit 0
