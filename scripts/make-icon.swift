// 깨비(Kkaebi) 앱 아이콘을 코드로 그린다(재현할 수 있게). 사용: swift scripts/make-icon.swift assets/icon
// 어두운 둥근 사각형(터미널 창) 안에 프롬프트 색으로 빛나는 도깨비 얼굴(뿔 둘, 눈, 송곳니 웃음)과 아래쪽 작은 프롬프트 >_
import AppKit

let outDir = CommandLine.arguments.count > 1 ? CommandLine.arguments[1] : "assets/icon"
let iconset = "\(outDir)/kkaebi.iconset"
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
    // 창 단추 점 셋(터미널 창이라는 표시, 흐리게)
    for (i, dot) in [c(0.93, 0.42, 0.38), c(0.96, 0.75, 0.32), c(0.45, 0.80, 0.42)].enumerated() {
        dot.withAlphaComponent(0.85).setFill()
        NSBezierPath(ovalIn: NSRect(x: s * (0.145 + CGFloat(i) * 0.045), y: s * 0.805, width: s * 0.03, height: s * 0.03)).fill()
    }
    // 뿔 둘(얼굴 뒤에 먼저 그려 밑동이 가려지게): 바깥으로 휘며 끝이 뾰족한 뿔. 안쪽·바깥쪽 선이 끝에서 각지게 만난다
    look.cursor.setFill()
    for side in [-1.0, 1.0] as [CGFloat] {
        func pt(_ x: CGFloat, _ y: CGFloat) -> NSPoint { NSPoint(x: s * (0.5 + side * x), y: s * y) }
        let h = NSBezierPath()
        h.move(to: pt(0.155, 0.62))                                        // 밑동 바깥
        h.curve(to: pt(0.20, 0.835), controlPoint1: pt(0.195, 0.69), controlPoint2: pt(0.21, 0.77))   // 끝
        h.curve(to: pt(0.06, 0.62), controlPoint1: pt(0.17, 0.77), controlPoint2: pt(0.08, 0.71))     // 밑동 안쪽
        h.close()
        h.fill()
    }
    // 얼굴: 아래가 조금 넓은 둥근 모양
    let head = NSBezierPath(roundedRect: NSRect(x: s * 0.285, y: s * 0.285, width: s * 0.43, height: s * 0.40),
                            xRadius: s * 0.19, yRadius: s * 0.18)
    look.prompt.setFill()
    head.fill()
    let ink = look.bottom.withAlphaComponent(1)
    // 눈썹(바깥이 조금 높아 장난스러움)
    let brow = NSBezierPath()
    brow.lineWidth = s * 0.028
    brow.lineCapStyle = .round
    brow.move(to: NSPoint(x: s * 0.375, y: s * 0.582)); brow.line(to: NSPoint(x: s * 0.445, y: s * 0.574))
    brow.move(to: NSPoint(x: s * 0.625, y: s * 0.582)); brow.line(to: NSPoint(x: s * 0.555, y: s * 0.574))
    ink.setStroke()
    brow.stroke()
    // 눈과 반짝임
    for ex in [0.41, 0.59] as [CGFloat] {
        ink.setFill()
        NSBezierPath(ovalIn: NSRect(x: s * (ex - 0.035), y: s * 0.475, width: s * 0.07, height: s * 0.075)).fill()
        look.cursor.setFill()
        NSBezierPath(ovalIn: NSRect(x: s * (ex - 0.008), y: s * 0.518, width: s * 0.022, height: s * 0.022)).fill()
    }
    // 웃는 입(아래로 둥근 반달)과 아래에서 솟은 송곳니 둘
    let mouth = NSBezierPath()
    mouth.move(to: NSPoint(x: s * 0.385, y: s * 0.425))
    mouth.curve(to: NSPoint(x: s * 0.615, y: s * 0.425),
                controlPoint1: NSPoint(x: s * 0.42, y: s * 0.325), controlPoint2: NSPoint(x: s * 0.58, y: s * 0.325))
    mouth.close()
    ink.setFill()
    mouth.fill()
    look.cursor.setFill()
    for fx in [0.445, 0.555] as [CGFloat] {
        let f = NSBezierPath()
        f.move(to: NSPoint(x: s * (fx - 0.022), y: s * 0.372))
        f.line(to: NSPoint(x: s * fx, y: s * 0.418))
        f.line(to: NSPoint(x: s * (fx + 0.022), y: s * 0.372))
        f.close()
        f.fill()
    }
    // 아래쪽 작은 프롬프트 >_ (터미널이라는 표시)
    let p = NSBezierPath()
    p.lineWidth = s * 0.03
    p.lineCapStyle = .round
    p.lineJoinStyle = .round
    p.move(to: NSPoint(x: s * 0.205, y: s * 0.235))
    p.line(to: NSPoint(x: s * 0.255, y: s * 0.200))
    p.line(to: NSPoint(x: s * 0.205, y: s * 0.165))
    look.letter.setStroke()
    p.stroke()
    look.letter.setFill()
    NSBezierPath(roundedRect: NSRect(x: s * 0.28, y: s * 0.155, width: s * 0.075, height: s * 0.028),
                 xRadius: s * 0.01, yRadius: s * 0.01).fill()
    NSGraphicsContext.restoreGraphicsState()
    return rep.representation(using: .png, properties: [:])!
}

for (name, px) in [("16x16", 16), ("16x16@2x", 32), ("32x32", 32), ("32x32@2x", 64), ("128x128", 128),
                   ("128x128@2x", 256), ("256x256", 256), ("256x256@2x", 512), ("512x512", 512), ("512x512@2x", 1024)] {
    try! draw(px).write(to: URL(fileURLWithPath: "\(iconset)/icon_\(name).png"))
}
try! draw(512).write(to: URL(fileURLWithPath: "\(outDir)/kkaebi-512.png"))
// `macos-icon`의 내장 이름: 앱에 넣는 256px 그림(Dock에만 올린다)
let vdir = "\(outDir)/variants"
try? FileManager.default.createDirectory(atPath: vdir, withIntermediateDirectories: true)
for (name, look) in variants {
    try! draw(256, look).write(to: URL(fileURLWithPath: "\(vdir)/\(name).png"))
}
print("ok: \(iconset), \(vdir)")
