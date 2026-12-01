// b-terminal 앱 아이콘을 코드로 그린다(재현할 수 있게). 사용: swift scripts/make-icon.swift assets/icon
// 어두운 둥근 사각형 위에 초록 프롬프트(>)와 밑줄 커서, 왼쪽 위에 작은 b
import AppKit

let outDir = CommandLine.arguments.count > 1 ? CommandLine.arguments[1] : "assets/icon"
let iconset = "\(outDir)/b-terminal.iconset"
try? FileManager.default.createDirectory(atPath: iconset, withIntermediateDirectories: true)

/// 색 조합 하나. 기본(official)과 `macos-icon`의 내장 이름 여덟(#1002)
struct Look {
    var top: NSColor, bottom: NSColor   // 바탕 그라데이션(위, 아래)
    var edge: NSColor                   // 가장자리 선
    var prompt: NSColor, cursor: NSColor, letter: NSColor
    var grid: NSColor? = nil            // 있으면 바탕에 모눈
}
func c(_ r: CGFloat, _ g: CGFloat, _ b: CGFloat, _ a: CGFloat = 1) -> NSColor { NSColor(red: r, green: g, blue: b, alpha: a) }
let official = Look(top: c(0.20, 0.22, 0.27), bottom: c(0.11, 0.12, 0.15), edge: NSColor(white: 1, alpha: 0.08),
                    prompt: c(0.60, 0.85, 0.48), cursor: c(0.85, 0.86, 0.89), letter: c(0.48, 0.68, 0.95))
/// 이름의 느낌만 따른 우리 그림의 색 변형이다(Ghostty의 그림이 아니다)
let variants: [(String, Look)] = [
    ("blueprint", Look(top: c(0.16, 0.38, 0.72), bottom: c(0.08, 0.22, 0.50), edge: c(1, 1, 1, 0.35),
                       prompt: c(0.95, 0.97, 1), cursor: c(0.95, 0.97, 1), letter: c(0.75, 0.88, 1), grid: c(1, 1, 1, 0.12))),
    ("chalkboard", Look(top: c(0.20, 0.33, 0.27), bottom: c(0.12, 0.22, 0.18), edge: c(0.55, 0.40, 0.25, 0.9),
                        prompt: c(0.96, 0.96, 0.90), cursor: c(0.98, 0.85, 0.55), letter: c(0.80, 0.90, 0.95))),
    ("microchip", Look(top: c(0.22, 0.24, 0.25), bottom: c(0.10, 0.11, 0.12), edge: c(0.85, 0.68, 0.30, 0.9),
                       prompt: c(0.90, 0.74, 0.35), cursor: c(0.78, 0.80, 0.82), letter: c(0.40, 0.80, 0.55), grid: c(0.85, 0.68, 0.30, 0.10))),
    ("glass", Look(top: c(0.80, 0.90, 0.98, 0.78), bottom: c(0.55, 0.72, 0.90, 0.78), edge: c(1, 1, 1, 0.7),
                   prompt: c(0.10, 0.28, 0.50), cursor: c(0.14, 0.34, 0.58), letter: c(1, 1, 1))),
    ("holographic", Look(top: c(0.62, 0.42, 0.95), bottom: c(0.20, 0.80, 0.78), edge: c(1, 1, 1, 0.5),
                         prompt: c(1, 1, 1), cursor: c(1.0, 0.92, 0.60), letter: c(1.0, 0.75, 0.90))),
    ("paper", Look(top: c(0.97, 0.95, 0.89), bottom: c(0.90, 0.87, 0.78), edge: c(0, 0, 0, 0.18),
                   prompt: c(0.15, 0.15, 0.17), cursor: c(0.75, 0.22, 0.18), letter: c(0.20, 0.32, 0.60))),
    ("retro", Look(top: c(0.09, 0.07, 0.03), bottom: c(0.02, 0.02, 0.01), edge: c(1.0, 0.70, 0.10, 0.45),
                   prompt: c(1.0, 0.72, 0.15), cursor: c(1.0, 0.72, 0.15), letter: c(0.80, 0.52, 0.08))),
    ("xray", Look(top: c(0.03, 0.06, 0.10), bottom: c(0.0, 0.01, 0.03), edge: c(0.55, 0.90, 1, 0.55),
                  prompt: c(0.70, 0.95, 1), cursor: c(0.92, 0.98, 1), letter: c(0.35, 0.70, 0.85))),
]

func draw(_ px: Int, _ look: Look = official) -> Data {
    let s = CGFloat(px)
    let rep = NSBitmapImageRep(bitmapDataPlanes: nil, pixelsWide: px, pixelsHigh: px, bitsPerSample: 8,
                               samplesPerPixel: 4, hasAlpha: true, isPlanar: false,
                               colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0)!
    NSGraphicsContext.saveGraphicsState()
    NSGraphicsContext.current = NSGraphicsContext(bitmapImageRep: rep)
    // macOS 아이콘 격자: 가장자리 여백 약 10%
    let inset = s * 0.1
    let rect = NSRect(x: inset, y: inset, width: s - inset * 2, height: s - inset * 2)
    let bg = NSBezierPath(roundedRect: rect, xRadius: rect.width * 0.225, yRadius: rect.width * 0.225)
    NSGradient(starting: look.top, ending: look.bottom)!.draw(in: bg, angle: -90)
    if let grid = look.grid {
        // 모눈: 바탕 모양 안에서만
        NSGraphicsContext.saveGraphicsState()
        bg.addClip()
        grid.setStroke()
        let g = NSBezierPath()
        g.lineWidth = max(1, s * 0.004)
        var v = rect.minX
        while v <= rect.maxX {
            g.move(to: NSPoint(x: v, y: rect.minY)); g.line(to: NSPoint(x: v, y: rect.maxY))
            g.move(to: NSPoint(x: rect.minX, y: v)); g.line(to: NSPoint(x: rect.maxX, y: v))
            v += rect.width / 10
        }
        g.stroke()
        NSGraphicsContext.restoreGraphicsState()
    }
    look.edge.setStroke()
    bg.lineWidth = max(1, s * 0.006)
    bg.stroke()
    // 프롬프트 >
    let green = look.prompt
    let p = NSBezierPath()
    p.lineWidth = s * 0.07
    p.lineCapStyle = .round
    p.lineJoinStyle = .round
    p.move(to: NSPoint(x: s * 0.30, y: s * 0.62))
    p.line(to: NSPoint(x: s * 0.46, y: s * 0.48))
    p.line(to: NSPoint(x: s * 0.30, y: s * 0.34))
    green.setStroke()
    p.stroke()
    // 커서 _
    look.cursor.setFill()
    NSBezierPath(roundedRect: NSRect(x: s * 0.52, y: s * 0.30, width: s * 0.20, height: s * 0.07),
                 xRadius: s * 0.02, yRadius: s * 0.02).fill()
    // 작은 b
    let font = NSFont.monospacedSystemFont(ofSize: s * 0.16, weight: .bold)
    let attrs: [NSAttributedString.Key: Any] = [.font: font, .foregroundColor: look.letter]
    ("b" as NSString).draw(at: NSPoint(x: s * 0.24, y: s * 0.66), withAttributes: attrs)
    NSGraphicsContext.restoreGraphicsState()
    return rep.representation(using: .png, properties: [:])!
}

for (name, px) in [("16x16", 16), ("16x16@2x", 32), ("32x32", 32), ("32x32@2x", 64), ("128x128", 128),
                   ("128x128@2x", 256), ("256x256", 256), ("256x256@2x", 512), ("512x512", 512), ("512x512@2x", 1024)] {
    try! draw(px).write(to: URL(fileURLWithPath: "\(iconset)/icon_\(name).png"))
}
try! draw(512).write(to: URL(fileURLWithPath: "\(outDir)/b-terminal-512.png"))
// `macos-icon`의 내장 이름: 앱에 넣는 256px 그림(Dock에만 올린다)
let vdir = "\(outDir)/variants"
try? FileManager.default.createDirectory(atPath: vdir, withIntermediateDirectories: true)
for (name, look) in variants {
    try! draw(256, look).write(to: URL(fileURLWithPath: "\(vdir)/\(name).png"))
}
print("ok: \(iconset), \(vdir)")
