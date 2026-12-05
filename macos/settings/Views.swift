import SwiftUI

struct SettingsView: View {
    @ObservedObject var store: SettingsStore

    var body: some View {
        VStack(spacing: 0) {
            if let schema = store.schema {
                TabView {
                    ForEach(schema.groups) { group in
                        GroupForm(group: group, store: store)
                            .tabItem { Label(group.title, systemImage: group.symbol) }
                    }
                }
            } else {
                Spacer()
                if store.error == nil { ProgressView() }
                Spacer()
            }
            Divider()
            HStack(alignment: .firstTextBaseline) {
                if let e = store.error {
                    Text(e).foregroundStyle(.red).font(.callout).textSelection(.enabled)
                }
                Spacer()
                Button("설정 파일 열기") { store.openConfigFile() }.disabled(store.schema == nil)
            }
            .padding(12)
        }
        .frame(minWidth: 560, idealWidth: 620, minHeight: 440, idealHeight: 560)
        .onAppear { store.load() }
    }
}

struct GroupForm: View {
    let group: Group
    @ObservedObject var store: SettingsStore

    var body: some View {
        Form {
            ForEach(group.items) { item in
                ItemRow(item: item, store: store).id("\(item.key)#\(store.revision)")
            }
        }
        .formStyle(.grouped)
    }
}

struct ItemRow: View {
    let item: Item
    let store: SettingsStore

    var body: some View {
        VStack(alignment: .leading, spacing: 4) {
            HStack {
                Text(item.title)
                Spacer()
                control
                if item.set {
                    Button("기본으로") { store.save(item.key, nil) }
                        .buttonStyle(.link)
                        .help("이 항목을 설정 파일에서 지우고 기본값으로 돌립니다")
                }
            }
            if !item.help.isEmpty {
                Text(item.help).font(.caption).foregroundStyle(.secondary).fixedSize(horizontal: false, vertical: true)
            }
        }
    }

    @ViewBuilder private var control: some View {
        switch item.kind {
        case .bool: BoolControl(item: item, store: store)
        // window-padding-x의 "2,4" 같은 쌍은 밀대로 못 보이므로 글 칸으로 보인다
        case .number where !item.value.isEmpty && Double(item.value) == nil: StringControl(item: item, store: store)
        case .number: NumberControl(item: item, store: store)
        case .enum: EnumControl(item: item, store: store)
        case .font, .theme: SearchControl(item: item, store: store)
        case .color: ColorControl(item: item, store: store)
        case .string: StringControl(item: item, store: store)
        }
    }
}

struct BoolControl: View {
    let item: Item
    let store: SettingsStore
    @State private var on = false

    var body: some View {
        Toggle(item.title, isOn: $on).labelsHidden()
            .onAppear { on = item.value == "true" }
            .onChange(of: on) { _, new in
                if new != (item.value == "true") { store.save(item.key, new ? "true" : "false") }
            }
    }
}

struct NumberControl: View {
    let item: Item
    let store: SettingsStore
    @State private var draft = 0.0

    private var lo: Double { item.min ?? 0 }
    private var hi: Double { Swift.max(item.max ?? lo + 100, lo + 1) }

    var body: some View {
        HStack {
            Slider(value: $draft, in: lo...hi, step: item.step ?? 1) { editing in
                if !editing { commit() } // 밀대는 놓을 때 저장
            }
            .frame(width: 180)
            TextField("", value: $draft, format: .number)
                .textFieldStyle(.roundedBorder)
                .multilineTextAlignment(.trailing)
                .frame(width: 64)
                .onSubmit { commit() } // 숫자 칸은 Enter에 저장
        }
        .onAppear { draft = Double(item.value) ?? Double(item.defaultValue) ?? lo }
    }

    private func commit() {
        let v = clampNumber(draft, min: item.min, max: item.max)
        draft = v
        let text = formatNumber(v)
        if text != formatNumber(Double(item.value) ?? .nan) { store.save(item.key, text) }
    }
}

struct EnumControl: View {
    let item: Item
    let store: SettingsStore
    @State private var pick = ""

    /// 설정 파일에 목록에 없는 값이 적혀 있어도 고른 것으로 보이게 한다
    private var options: [Option] {
        item.options.contains { $0.value == item.value } ? item.options : item.options + [Option(value: item.value, title: "지금 값: \(item.value)")]
    }

    var body: some View {
        Picker(item.title, selection: $pick) {
            ForEach(options, id: \.value) { Text($0.title).tag($0.value) }
        }
        .labelsHidden()
        .fixedSize()
        .onAppear { pick = item.value }
        .onChange(of: pick) { _, new in if new != item.value { store.save(item.key, new) } }
    }
}

/// 항목이 많은 font·theme: 검색되는 목록을 띄우는 단추
struct SearchControl: View {
    let item: Item
    let store: SettingsStore
    @State private var open = false
    @State private var query = ""

    private var current: String {
        item.options.first { $0.value == item.value }?.title ?? (item.value.isEmpty ? "기본" : "지금 값: \(item.value)")
    }
    private var shown: [Option] {
        let q = query.trimmingCharacters(in: .whitespaces)
        return q.isEmpty ? item.options : item.options.filter { $0.title.localizedCaseInsensitiveContains(q) || $0.value.localizedCaseInsensitiveContains(q) }
    }

    var body: some View {
        Button { open = true } label: {
            HStack(spacing: 4) { Text(current).lineLimit(1); Image(systemName: "chevron.up.chevron.down").font(.caption2) }
        }
        .popover(isPresented: $open, arrowEdge: .bottom) {
            VStack(spacing: 8) {
                TextField("검색", text: $query).textFieldStyle(.roundedBorder)
                List(shown, id: \.value) { o in
                    Button {
                        open = false
                        if o.value != item.value { store.save(item.key, o.value) }
                    } label: {
                        HStack {
                            Text(o.title)
                            Spacer()
                            if o.value == item.value { Image(systemName: "checkmark") }
                        }
                        .contentShape(Rectangle())
                    }
                    .buttonStyle(.plain)
                }
            }
            .padding(10)
            .frame(width: 280, height: 320)
        }
    }
}

struct StringControl: View {
    let item: Item
    let store: SettingsStore
    @State private var text = ""

    var body: some View {
        TextField(item.defaultValue.isEmpty ? "기본값" : item.defaultValue, text: $text)
            .textFieldStyle(.roundedBorder)
            .frame(width: 240)
            .onAppear { text = item.value }
            .onSubmit { if text != item.value { store.save(item.key, text) } } // Enter에 저장
    }
}

struct ColorControl: View {
    let item: Item
    let store: SettingsStore
    @State private var color = Color.gray
    @State private var pending: Task<Void, Never>?
    @State private var ready = false

    var body: some View {
        ColorPicker(item.title, selection: $color, supportsOpacity: false)
            .labelsHidden()
            .onAppear {
                let (r, g, b) = parseHexColor(item.value) ?? parseHexColor(item.defaultValue) ?? (0.5, 0.5, 0.5)
                color = Color(.sRGB, red: r, green: g, blue: b)
                DispatchQueue.main.async { ready = true }
            }
            .onChange(of: color) { _, new in
                guard ready, let hex = hex(new), hex != item.value.lowercased() else { return }
                // 고르는 동안 값이 계속 바뀌므로 멈춘 뒤 한 번만 저장한다
                pending?.cancel()
                pending = Task {
                    try? await Task.sleep(nanoseconds: 700_000_000)
                    if !Task.isCancelled { store.save(item.key, hex) }
                }
            }
    }

    private func hex(_ c: Color) -> String? {
        guard let n = NSColor(c).usingColorSpace(.sRGB) else { return nil }
        return formatHexColor(Double(n.redComponent), Double(n.greenComponent), Double(n.blueComponent))
    }
}
