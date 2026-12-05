// 깨비 실행 파일(+settings-schema, +set-config)과 btctl(reload-config)을 부른다.
// 모두 Process에 인자 배열로 넘기며 셸 문자열을 잇지 않는다.
import Foundation

struct RunResult {
    var status: Int32
    var out: Data
    var err: String
}

enum Runner {
    /// 앱이 넘긴 깨비 실행 파일. 없으면 이 실행 파일 옆의 kkaebi(앱 묶음 안에서 직접 띄운 경우)
    static var kkaebiBin: String? {
        if let p = ProcessInfo.processInfo.environment["KKAEBI_BIN"], !p.isEmpty { return p }
        let sibling = URL(fileURLWithPath: CommandLine.arguments[0]).deletingLastPathComponent().appendingPathComponent("kkaebi").path
        return FileManager.default.isExecutableFile(atPath: sibling) ? sibling : nil
    }

    static func run(_ program: String, _ args: [String], env: [String: String] = [:]) -> RunResult {
        let p = Process()
        p.executableURL = URL(fileURLWithPath: program)
        p.arguments = args
        if !env.isEmpty { p.environment = ProcessInfo.processInfo.environment.merging(env) { _, new in new } }
        let out = Pipe(), err = Pipe()
        p.standardOutput = out
        p.standardError = err
        p.standardInput = FileHandle.nullDevice
        do { try p.run() } catch {
            return RunResult(status: 127, out: Data(), err: "\(program)를 실행하지 못했습니다: \(error.localizedDescription)")
        }
        // 두 파이프를 따로 비워야 한쪽이 가득 차 멈추지 않는다
        var errData = Data()
        let g = DispatchGroup()
        g.enter()
        DispatchQueue.global().async {
            errData = (try? err.fileHandleForReading.readToEnd()) ?? Data()
            g.leave()
        }
        let outData = (try? out.fileHandleForReading.readToEnd()) ?? Data()
        g.wait()
        p.waitUntilExit()
        let msg = String(decoding: errData, as: UTF8.self).trimmingCharacters(in: .whitespacesAndNewlines)
        return RunResult(status: p.terminationStatus, out: outData, err: msg)
    }

    static func loadSchema() -> Result<Schema, SettingsError> {
        guard let bin = kkaebiBin else { return .failure(SettingsError("깨비 실행 파일을 찾지 못했습니다")) }
        let r = run(bin, ["+settings-schema"])
        guard r.status == 0 else { return .failure(SettingsError(r.err.isEmpty ? "설정 목록을 읽지 못했습니다" : r.err)) }
        do { return .success(try Schema.parse(r.out)) } catch {
            return .failure(SettingsError("설정 목록을 해석하지 못했습니다: \(error.localizedDescription)"))
        }
    }

    /// 값을 저장한다(value가 nil이면 기본값으로). 성공하면 실행 중인 깨비에 반영을 알린다
    static func save(key: String, value: String?) -> SettingsError? {
        guard let bin = kkaebiBin else { return SettingsError("깨비 실행 파일을 찾지 못했습니다") }
        let args = value.map { ["+set-config", key, $0] } ?? ["+set-config", "--reset", key]
        let r = run(bin, args)
        guard r.status == 0 else { return SettingsError(r.err.isEmpty ? "저장하지 못했습니다" : r.err) }
        reloadRunningApp(kkaebi: bin)
        return nil
    }

    /// 실행 중인 깨비가 설정을 다시 읽게 한다. 소켓이 없으면(앱 밖에서 띄움) 조용히 건너뛴다.
    /// 반영 실패는 저장 실패가 아니므로 오류로 올리지 않는다(파일에는 이미 적혔다)
    static func reloadRunningApp(kkaebi: String) {
        let env = ProcessInfo.processInfo.environment
        guard let sock = env["BT_SOCKET"], !sock.isEmpty else { return }
        let btctl = URL(fileURLWithPath: kkaebi).deletingLastPathComponent().appendingPathComponent("btctl").path
        _ = run(btctl, ["reload-config"], env: ["BT_SOCKET": sock])
    }
}

struct SettingsError: Error, Equatable {
    var message: String
    init(_ m: String) { message = m }
}
