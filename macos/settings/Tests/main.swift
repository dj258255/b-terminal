// 해석 시험: swiftc Schema.swift Tests/main.swift 로 빌드해 fixture.json 경로를 인자로 실행한다(scripts/test-macos-settings.sh)
import Foundation

var failed = 0
func check(_ ok: Bool, _ what: String) {
    if !ok { failed += 1; print("실패: \(what)") }
}

let path = CommandLine.arguments.count > 1 ? CommandLine.arguments[1] : "macos/settings/fixture.json"
do {
    let s = try Schema.parse(Data(contentsOf: URL(fileURLWithPath: path)))
    check(s.version == 1, "version")
    check(s.configPath == "/home/user/.config/kkaebi/config", "config_path")
    check(s.groups.count == 3, "그룹 3개")
    let items = s.groups.flatMap(\.items)
    check(items.count == 9, "항목 9개")
    let size = items.first { $0.key == "font-size" }!
    check(size.kind == .number && size.min == 6 && size.max == 72 && size.step == 0.5, "number 범위")
    check(size.value == "15" && size.defaultValue == "13" && size.set, "value·default·set")
    check(items.first { $0.key == "font-family" }!.options.count == 5, "font 옵션")
    check(items.first { $0.key == "font-thicken" }!.kind == .bool, "bool")
    check(items.first { $0.key == "theme" }!.kind == .theme, "theme")
    check(items.first { $0.key == "cursor-color" }!.kind == .color, "color")
    check(items.first { $0.key == "cursor-style" }!.kind == .enum, "enum")
    check(items.first { $0.key == "future-thing" }!.kind == .string, "모르는 type은 string")
    check(s.groups[0].symbol == "textformat", "symbol")
} catch {
    failed += 1
    print("실패: 해석 오류 \(error)")
}

// 선택 항목이 빠진 JSON도 받는다
let lean = #"{"version":1,"config_path":"/c","groups":[{"id":"a","items":[{"key":"k","type":"bool"}]}]}"#
if let s = try? Schema.parse(Data(lean.utf8)) {
    check(s.groups[0].title == "a" && s.groups[0].items[0].value == "" && !s.groups[0].items[0].set, "빠진 필드 기본값")
} else { failed += 1; print("실패: 가벼운 JSON") }
check((try? Schema.parse(Data("not json".utf8))) == nil, "깨진 JSON은 오류")

check(formatNumber(13) == "13" && formatNumber(13.5) == "13.5" && formatNumber(-2) == "-2", "formatNumber")
check(clampNumber(100, min: 6, max: 72) == 72 && clampNumber(1, min: 6, max: 72) == 6 && clampNumber(9, min: nil, max: nil) == 9, "clampNumber")
check(parseHexColor("#ff8000")! == (1, Double(0x80) / 255, 0), "parseHexColor")
check(parseHexColor("") == nil && parseHexColor("#12") == nil && parseHexColor("zzzzzz") == nil, "잘못된 색")
check(formatHexColor(1, 0.5, 0) == "#ff8000", "formatHexColor")

print(failed == 0 ? "모두 통과" : "\(failed)건 실패")
exit(failed == 0 ? 0 : 1)
