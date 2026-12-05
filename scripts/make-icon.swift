// 깨비(Kkaebi) 앱 아이콘을 코드로 그린다(재현할 수 있게). 사용: swift scripts/make-icon.swift assets/icon
// 어두운 둥근 사각형(터미널 화면) 왼쪽 위에 푸른 도깨비불 얼굴(혀 셋 불꽃, 밝은 속불, 터미널 글자 눈 `>` `-`)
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
    var flameTop: NSColor? = nil        // 불꽃 위쪽 색(없으면 prompt를 흰색 쪽으로 밝힘)
    var core: NSColor? = nil            // 속불 색(없으면 prompt를 더 밝힘)
    var ink: NSColor? = nil             // 눈 색(없으면 bottom)
}
func c(_ r: CGFloat, _ g: CGFloat, _ b: CGFloat, _ a: CGFloat = 1) -> NSColor { NSColor(srgbRed: r, green: g, blue: b, alpha: a) }
func hex(_ x: UInt32) -> NSColor { c(CGFloat((x >> 16) & 255) / 255, CGFloat((x >> 8) & 255) / 255, CGFloat(x & 255) / 255) }
let official = Look(top: hex(0x33384A), bottom: hex(0x1C1F26), edge: c(1, 1, 1, 0),
                    prompt: hex(0x4C9BFF), cursor: hex(0xCFF1FF), letter: hex(0x7CC8FF),
                    flameTop: hex(0x7CC8FF), core: hex(0xCFF1FF), ink: hex(0x14213A))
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

/// 도깨비불 모양: 아래는 둥글고 위는 혀 셋(오른쪽 작은 혀, 가운데 큰 혀는 끝이 오른쪽으로 휨, 왼쪽 혀).
/// `shrink`는 아래 가운데(0.5, 0.285)를 기준으로 줄이는 비율(속불)
func flame(_ s: CGFloat, shrink: CGFloat = 1) -> NSBezierPath {
    func p(_ x: CGFloat, _ y: CGFloat) -> NSPoint { NSPoint(x: s * (0.5 + (x - 0.5) * shrink), y: s * (0.285 + (y - 0.285) * shrink)) }
    let f = NSBezierPath()
    f.move(to: p(0.5, 0.285))
    f.curve(to: p(0.715, 0.48), controlPoint1: p(0.64, 0.285), controlPoint2: p(0.715, 0.36))
    f.curve(to: p(0.665, 0.70), controlPoint1: p(0.715, 0.58), controlPoint2: p(0.70, 0.64))
    f.curve(to: p(0.615, 0.635), controlPoint1: p(0.655, 0.67), controlPoint2: p(0.635, 0.645))
    f.curve(to: p(0.565, 0.86), controlPoint1: p(0.625, 0.72), controlPoint2: p(0.62, 0.80))
    f.curve(to: p(0.43, 0.655), controlPoint1: p(0.50, 0.79), controlPoint2: p(0.44, 0.72))
    f.curve(to: p(0.345, 0.745), controlPoint1: p(0.40, 0.685), controlPoint2: p(0.36, 0.71))
    f.curve(to: p(0.285, 0.48), controlPoint1: p(0.30, 0.67), controlPoint2: p(0.285, 0.57))
    f.curve(to: p(0.5, 0.285), controlPoint1: p(0.285, 0.36), controlPoint2: p(0.36, 0.285))
    f.close()
    return f
}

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
    // 도깨비불(푸른 불꽃)은 화면 왼쪽 위에 첫 글자처럼 작게 둔다(Ghostty 아이콘의 배치를 따름). 가운데 기준으로 그리고 옮겨 줄인다
    let k: CGFloat = 0.70
    NSGraphicsContext.saveGraphicsState()
    let move = NSAffineTransform()
    move.translateX(by: s * (0.19 - 0.285 * k), yBy: s * (0.77 - 0.80 * k))
    move.scale(by: k)
    move.concat()
    let base = look.prompt
    // 어두운 불꽃(paper·glass)은 흰색 쪽으로 밝히면 회색이 되고 밝은 눈이 속불에 묻힌다. 조금만 밝히고 속불은 강조색(cursor)으로
    let dark = (base.usingColorSpace(.sRGB)?.brightnessComponent ?? 1) < 0.6
    let top = look.flameTop ?? base.blended(withFraction: dark ? 0.15 : 0.35, of: .white) ?? base
    NSGradient(starting: base, ending: top)!.draw(in: flame(s), angle: 90)   // 위로 갈수록 밝게
    // 속불: 같은 불꽃을 아래 가운데를 기준으로 줄여 겹친다
    (look.core ?? (dark ? look.cursor : base.blended(withFraction: 0.7, of: .white) ?? base)).withAlphaComponent(0.55).setFill()
    flame(s, shrink: 0.55).fill()
    // 눈은 터미널 글자: 왼눈 `>`(프롬프트), 오른눈 `-`. 글꼴이 아니라 선으로 그리고 끝과 꺾임을 둥글게 해 작은 크기에서도 남게 한다
    let eyes = NSBezierPath()
    eyes.lineWidth = s * 0.042
    eyes.lineCapStyle = .round
    eyes.lineJoinStyle = .round
    let cy: CGFloat = 0.465, w: CGFloat = 0.05, h: CGFloat = 0.055
    eyes.move(to: NSPoint(x: s * (0.40 - w / 2), y: s * (cy + h)))
    eyes.line(to: NSPoint(x: s * (0.40 + w / 2), y: s * cy))
    eyes.line(to: NSPoint(x: s * (0.40 - w / 2), y: s * (cy - h)))
    eyes.move(to: NSPoint(x: s * (0.60 - w * 0.7), y: s * cy))
    eyes.line(to: NSPoint(x: s * (0.60 + w * 0.7), y: s * cy))
    (look.ink ?? look.bottom.withAlphaComponent(1)).setStroke()
    eyes.stroke()
    NSGraphicsContext.restoreGraphicsState()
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
