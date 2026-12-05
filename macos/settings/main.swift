// kkaebi-settings: 앱 묶음의 Contents/MacOS/ 안에서 도는 설정 창(#1081).
// Bundle.main이 Kkaebi.app이 되므로 Dock에 두 번째 아이콘이 생기지 않게 accessory로 띄운다.
// 메뉴 막대가 없으니 Cmd+W·Esc·Cmd+Q를 직접 받는다. 하나만 돈다(아래 lock).
import AppKit
import SwiftUI

let raiseName = Notification.Name("kkaebi.settings.raise")

/// 하나만 돌게 하는 잠금. 이미 떠 있으면 그쪽 창을 앞으로 올리라고 알리고 이쪽은 끝낸다.
/// 앱 쪽에서 새로 띄우지 않게 하는 것보다 간단하고, 앱이 어떻게 띄우든(메뉴·단축키·여러 창) 같다
func acquireSingleInstance() -> Bool {
    let dir = ProcessInfo.processInfo.environment["TMPDIR"] ?? NSTemporaryDirectory()
    let path = (dir as NSString).appendingPathComponent("kkaebi-settings.lock")
    let fd = open(path, O_CREAT | O_RDWR, 0o600)
    if fd < 0 { return true } // 잠금을 못 만들면 막지 않는다
    return flock(fd, LOCK_EX | LOCK_NB) == 0 // fd는 프로세스가 끝날 때까지 연 채로 둔다
}

@MainActor final class AppDelegate: NSObject, NSApplicationDelegate {
    let store = SettingsStore()
    var window: NSWindow?
    var monitor: Any?

    func applicationDidFinishLaunching(_ n: Notification) {
        let w = NSWindow(
            contentRect: NSRect(x: 0, y: 0, width: 620, height: 560),
            styleMask: [.titled, .closable, .miniaturizable, .resizable],
            backing: .buffered, defer: false)
        w.title = "설정"
        w.isReleasedWhenClosed = false
        w.contentView = NSHostingView(rootView: SettingsView(store: store))
        w.center()
        window = w
        // 개발용 fixture로 띄울 때는 다른 앱의 초점을 뺏지 않고 뒤에 띄운다
        if ProcessInfo.processInfo.environment["KKAEBI_SETTINGS_FIXTURE"] == nil {
            w.makeKeyAndOrderFront(nil)
            NSApp.activate(ignoringOtherApps: true)
        } else {
            w.orderBack(nil)
        }
        DistributedNotificationCenter.default().addObserver(forName: raiseName, object: nil, queue: .main) { [weak self] _ in
            MainActor.assumeIsolated {
                self?.window?.makeKeyAndOrderFront(nil)
                NSApp.activate(ignoringOtherApps: true)
            }
        }
        monitor = NSEvent.addLocalMonitorForEvents(matching: .keyDown) { [weak self] e in self?.key(e) ?? e }
    }

    func key(_ e: NSEvent) -> NSEvent? {
        let cmd = e.modifierFlags.intersection(.deviceIndependentFlagsMask) == .command
        if e.keyCode == 53, e.modifierFlags.intersection(.deviceIndependentFlagsMask).isEmpty { // Esc
            // 목록 팝업이 떠 있으면 그것만 닫는다
            if window?.attachedSheet == nil, NSApp.windows.count == 1 { window?.close(); return nil }
            return e
        }
        guard cmd, let ch = e.charactersIgnoringModifiers else { return e }
        switch ch {
        case "w": window?.close(); return nil
        case "q": NSApp.terminate(nil); return nil
        // 메뉴 막대가 없어 글 칸의 편집 단축키가 저절로 안 오므로 보낸다
        case "c": NSApp.sendAction(#selector(NSText.copy(_:)), to: nil, from: nil); return nil
        case "v": NSApp.sendAction(#selector(NSText.paste(_:)), to: nil, from: nil); return nil
        case "x": NSApp.sendAction(#selector(NSText.cut(_:)), to: nil, from: nil); return nil
        case "a": NSApp.sendAction(#selector(NSText.selectAll(_:)), to: nil, from: nil); return nil
        default: return e
        }
    }

    func applicationShouldTerminateAfterLastWindowClosed(_ app: NSApplication) -> Bool { true }
}

if !acquireSingleInstance() {
    DistributedNotificationCenter.default().postNotificationName(raiseName, object: nil, userInfo: nil, deliverImmediately: true)
    exit(0)
}
let app = NSApplication.shared
app.setActivationPolicy(.accessory)
MainActor.assumeIsolated {
    let delegate = AppDelegate()
    app.delegate = delegate
    app.run()
}
