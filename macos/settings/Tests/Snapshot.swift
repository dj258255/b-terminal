// 개발용: 창을 화면에 띄우지 않고 설정 화면을 PNG로 그린다. fixture.json을 읽는다(KKAEBI_SETTINGS_FIXTURE).
// 사용: scripts/test-macos-settings.sh --snapshot 출력.png [탭 번호]
import AppKit
import SwiftUI

@main
struct Snapshot {
    @MainActor static func main() {
        let out = CommandLine.arguments.count > 1 ? CommandLine.arguments[1] : "settings.png"
        let app = NSApplication.shared
        app.setActivationPolicy(.prohibited)
        let store = SettingsStore()
        store.load()
        let host = NSHostingView(rootView: SettingsView(store: store).frame(width: 620, height: 560))
        let w = NSWindow(contentRect: NSRect(x: 0, y: 0, width: 620, height: 560), styleMask: [.titled], backing: .buffered, defer: false)
        w.contentView = host
        host.layoutSubtreeIfNeeded()
        RunLoop.current.run(until: Date().addingTimeInterval(0.5))
        host.layoutSubtreeIfNeeded()
        guard let rep = host.bitmapImageRepForCachingDisplay(in: host.bounds) else { print("그리지 못했습니다"); exit(1) }
        host.cacheDisplay(in: host.bounds, to: rep)
        try? rep.representation(using: .png, properties: [:])?.write(to: URL(fileURLWithPath: out))
        print("그렸습니다: \(out)")
    }
}
