// +settings-schema JSON의 해석(계약 version 1). Foundation만 쓴다: 시험 실행 파일도 이 파일을 그대로 빌드한다.
import Foundation

enum ItemKind: String {
    case bool, number, `enum`, string, color, font, theme
}

struct Option: Codable, Hashable {
    var value: String
    var title: String
}

struct Item: Codable, Identifiable, Equatable {
    var key: String
    var title: String
    var help: String
    /// 계약의 type 글. 모르는 값은 `kind`에서 string으로 본다
    var type: String
    var min: Double?
    var max: Double?
    var step: Double?
    var defaultValue: String
    var value: String
    var set: Bool
    var options: [Option]

    var id: String { key }
    var kind: ItemKind { ItemKind(rawValue: type) ?? .string }

    enum CodingKeys: String, CodingKey {
        case key, title, help, type, min, max, step, options, value, set
        case defaultValue = "default"
    }

    init(from decoder: Decoder) throws {
        let c = try decoder.container(keyedBy: CodingKeys.self)
        key = try c.decode(String.self, forKey: .key)
        title = try c.decodeIfPresent(String.self, forKey: .title) ?? key
        help = try c.decodeIfPresent(String.self, forKey: .help) ?? ""
        type = try c.decodeIfPresent(String.self, forKey: .type) ?? "string"
        min = try c.decodeIfPresent(Double.self, forKey: .min)
        max = try c.decodeIfPresent(Double.self, forKey: .max)
        step = try c.decodeIfPresent(Double.self, forKey: .step)
        defaultValue = try c.decodeIfPresent(String.self, forKey: .defaultValue) ?? ""
        value = try c.decodeIfPresent(String.self, forKey: .value) ?? ""
        set = try c.decodeIfPresent(Bool.self, forKey: .set) ?? false
        options = try c.decodeIfPresent([Option].self, forKey: .options) ?? []
    }

    init(key: String, title: String, help: String = "", type: String, defaultValue: String = "", value: String = "", set: Bool = false) {
        self.key = key
        self.title = title
        self.help = help
        self.type = type
        self.defaultValue = defaultValue
        self.value = value
        self.set = set
        self.options = []
    }
}

struct Group: Codable, Identifiable, Equatable {
    var id: String
    var title: String
    var symbol: String
    var items: [Item]

    enum CodingKeys: String, CodingKey { case id, title, symbol, items }

    init(from decoder: Decoder) throws {
        let c = try decoder.container(keyedBy: CodingKeys.self)
        id = try c.decode(String.self, forKey: .id)
        title = try c.decodeIfPresent(String.self, forKey: .title) ?? id
        symbol = try c.decodeIfPresent(String.self, forKey: .symbol) ?? "gearshape"
        items = try c.decodeIfPresent([Item].self, forKey: .items) ?? []
    }
}

struct Schema: Codable, Equatable {
    var version: Int
    var configPath: String
    var groups: [Group]

    enum CodingKeys: String, CodingKey {
        case version, groups
        case configPath = "config_path"
    }

    static func parse(_ data: Data) throws -> Schema {
        try JSONDecoder().decode(Schema.self, from: data)
    }
}

/// 설정 파일 문법의 숫자 글. 정수면 소수점 없이("13"), 아니면 짧게("13.5")
func formatNumber(_ d: Double) -> String {
    if d == d.rounded(), abs(d) < 1e15 { return String(Int64(d)) }
    return String(d)
}

/// 숫자 칸에서 읽은 값을 min·max 안으로 맞춘다
func clampNumber(_ d: Double, min lo: Double?, max hi: Double?) -> Double {
    var v = d
    if let lo, v < lo { v = lo }
    if let hi, v > hi { v = hi }
    return v
}

/// `#rrggbb` → (r, g, b) 0...1. 비었거나 모양이 틀리면 nil
func parseHexColor(_ s: String) -> (Double, Double, Double)? {
    var t = s.trimmingCharacters(in: .whitespaces)
    if t.hasPrefix("#") { t.removeFirst() }
    guard t.count == 6, let n = UInt32(t, radix: 16) else { return nil }
    return (Double((n >> 16) & 0xff) / 255, Double((n >> 8) & 0xff) / 255, Double(n & 0xff) / 255)
}

/// 0...1 값 셋 → `#rrggbb`
func formatHexColor(_ r: Double, _ g: Double, _ b: Double) -> String {
    func byte(_ x: Double) -> Int { Int((Swift.min(Swift.max(x, 0), 1) * 255).rounded()) }
    return String(format: "#%02x%02x%02x", byte(r), byte(g), byte(b))
}
