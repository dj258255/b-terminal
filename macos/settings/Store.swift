// 화면이 보는 상태. 저장은 백그라운드에서 하고 결과만 메인에서 반영한다.
import Foundation
import SwiftUI

@MainActor
final class SettingsStore: ObservableObject {
    @Published var schema: Schema?
    /// 마지막 저장·읽기 실패의 표준 오류 글(창 아래에 빨갛게 보인다)
    @Published var error: String?
    /// 올릴 때마다 항목 조작 상태(밀대 위치·입력 중 글)를 서버 값으로 다시 만든다. 저장이 실패했을 때 조작을 원래 값으로 되돌리는 길
    @Published var revision = 0

    /// 개발용: KKAEBI_SETTINGS_FIXTURE=JSON 경로. 깨비를 부르지 않고 이 파일로 창을 그리고, 저장은 메모리에서만 한다.
    /// 값이 "fail"이면 실패를 흉내 내 빨간 오류 줄과 되돌림을 볼 수 있다
    private let fixture: String? = {
        let v = ProcessInfo.processInfo.environment["KKAEBI_SETTINGS_FIXTURE"]
        return (v?.isEmpty ?? true) ? nil : v
    }()

    func load() {
        if let fixture {
            guard schema == nil else { return }
            do { schema = try Schema.parse(Data(contentsOf: URL(fileURLWithPath: fixture))) } catch {
                self.error = "시험용 파일을 읽지 못했습니다: \(error.localizedDescription)"
            }
            return
        }
        Task {
            let r = await Task.detached { Runner.loadSchema() }.value
            switch r {
            case .success(let s): schema = s
            case .failure(let e): error = e.message
            }
            revision += 1
        }
    }

    /// value가 nil이면 기본값으로
    func save(_ key: String, _ value: String?) {
        if fixture != nil {
            if value == "fail" {
                error = "시험용 실패입니다: \(key)"
            } else {
                error = nil
                mutate(key) { item in
                    item.set = value != nil
                    item.value = value ?? item.defaultValue
                }
            }
            revision += 1
            return
        }
        Task {
            let err = await Task.detached { Runner.save(key: key, value: value) }.value
            if let err {
                error = err.message
                revision += 1
            } else {
                error = nil
                load()
            }
        }
    }

    private func mutate(_ key: String, _ f: (inout Item) -> Void) {
        guard var s = schema else { return }
        for gi in s.groups.indices {
            for ii in s.groups[gi].items.indices where s.groups[gi].items[ii].key == key {
                f(&s.groups[gi].items[ii])
            }
        }
        schema = s
    }

    /// config_path를 기본 글 편집기로 연다(`open -t`와 같은 결과). 없으면 빈 파일을 만든다
    func openConfigFile() {
        guard let path = schema?.configPath else { return }
        let url = URL(fileURLWithPath: path)
        let fm = FileManager.default
        if !fm.fileExists(atPath: path) {
            try? fm.createDirectory(at: url.deletingLastPathComponent(), withIntermediateDirectories: true)
            fm.createFile(atPath: path, contents: nil)
        }
        let ws = NSWorkspace.shared
        if let editor = ws.urlForApplication(toOpen: .plainText) {
            ws.open([url], withApplicationAt: editor, configuration: NSWorkspace.OpenConfiguration())
        } else {
            ws.open(url)
        }
    }
}
