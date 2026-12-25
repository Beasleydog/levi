// A real mouse for checks: mouse move x y | click x y | right x y | drag x y x2 y2 | info
import AppKit
let a = CommandLine.arguments
func n(_ i: Int) -> Double { Double(a[i])! }
func post(_ t: CGEventType, _ x: Double, _ y: Double, _ b: CGMouseButton = .left) {
    CGEvent(mouseEventSource: nil, mouseType: t, mouseCursorPosition: CGPoint(x: x, y: y), mouseButton: b)!.post(tap: .cghidEventTap)
    usleep(60000)
}
switch a[1] {
case "move": post(.mouseMoved, n(2) - 3, n(3)); post(.mouseMoved, n(2), n(3))
case "click": post(.mouseMoved, n(2), n(3)); usleep(250000); post(.leftMouseDown, n(2), n(3)); post(.leftMouseUp, n(2), n(3))
case "right": post(.mouseMoved, n(2), n(3)); usleep(250000); post(.rightMouseDown, n(2), n(3), .right); post(.rightMouseUp, n(2), n(3), .right)
case "drag":
    post(.mouseMoved, n(2), n(3)); usleep(250000); post(.leftMouseDown, n(2), n(3)); usleep(200000)
    for i in 1...20 { let k = Double(i) / 20; post(.leftMouseDragged, n(2) + (n(4) - n(2)) * k, n(3) + (n(5) - n(3)) * k) }
    usleep(400000); post(.leftMouseUp, n(4), n(5))
case "house":
    for w in CGWindowListCopyWindowInfo([.optionOnScreenOnly], 0) as! [[String: Any]] where w["kCGWindowLayer"] as! Int == 0 && (w["kCGWindowOwnerName"] as? String ?? "").contains("Levi") {
        let b = w["kCGWindowBounds"] as! [String: Double]; print(b["X"]!, b["Y"]!, b["Width"]!, b["Height"]!)
    }
case "bar":
    for w in CGWindowListCopyWindowInfo([.optionOnScreenOnly], 0) as! [[String: Any]] where w["kCGWindowLayer"] as! Int == 25 {
        let b = w["kCGWindowBounds"] as! [String: Double]; if b["Y"]! < 30 { print(b["X"]!, b["Width"]!) }
    }
default:
    for s in NSScreen.screens { print(Int(s.frame.width), Int(s.frame.height), Int(s.backingScaleFactor), s.visibleFrame) }
    print("may move the mouse:", CGPreflightPostEventAccess(), "may look:", CGPreflightScreenCaptureAccess())
    let all = CGWindowListCopyWindowInfo([.optionOnScreenOnly], 0) as! [[String: Any]]
    for w in all { print(w["kCGWindowOwnerName"] ?? "", w["kCGWindowLayer"] ?? "", w["kCGWindowBounds"] ?? "") }
}
