import Foundation
import SwiftUI

/// 앱이 쓰는 `widget.json`(um-app `widgets.rs`의 `export`).
struct Usage: Decodable {
    struct Limit: Decodable {
        let kind: String
        let label: String
        let used: Double
        let resetAt: Double?
        let window: Double
        var reset: Date? { resetAt.map { Date(timeIntervalSince1970: $0) } }
    }
    struct Bar: Decodable { let day: String; let value: Double; let text: String }
    struct Model: Decodable { let name: String; let share: Double; let text: String }
    struct AI: Decodable, Identifiable {
        let id: String
        let name: String
        let color: String
        let failed: Bool
        let limits: [Limit]
        let trend: [[Double]]
        let days: [Bar]
        let heat: [[Double]]
        let pace: String?
        var main: Limit? { limits.first { $0.kind == "five" } ?? limits.first }
        var weekly: Limit? { limits.first { $0.kind == "weekly" } }
        var tint: Color {
            let c = Color(hex: color)
            // 흰색에 가까운 색은 밝은 바탕에서 보이지 않으므로 글자색을 쓴다.
            return color.lowercased() == "#ffffff" ? .primary : c
        }
    }
    let at: Double
    let remaining: Bool
    let main: String
    let hours: Int
    let since: Double
    let warn: Bool
    let w75: String
    let w90: String
    let ais: [AI]
    let tokens: [Bar]?
    let models: [Model]?

    /// 앱 설정에 따라 남은 비율이나 쓴 비율.
    func shown(_ used: Double) -> Double { min(max(remaining ? 100 - used : used, 0), 100) }
    func percent(_ used: Double) -> String { "\(Int(shown(used).rounded()))%" }
    func color(_ ai: AI, _ used: Double) -> Color {
        if warn && used >= 90 { return Color(hex: w90) }
        if warn && used >= 75 { return Color(hex: w75) }
        return ai.tint
    }
    /// 고른 AI. 고르지 않았거나 없어졌으면 앱이 정한 AI.
    func find(_ id: String?) -> AI? { ais.first { $0.id == id } ?? ais.first { $0.id == main } ?? ais.first }

    static func load() -> Usage? {
        // 샌드박스 안에서 NSHomeDirectory()는 확장의 폴더라 실제 홈을 따로 구한다.
        guard let home = getpwuid(getuid())?.pointee.pw_dir else { return nil }
        let dir = Bundle.main.object(forInfoDictionaryKey: "UMDataDir") as? String ?? "UsageMeter"
        let file = "\(String(cString: home))/Library/Application Support/\(dir)/widget.json"
        guard let data = FileManager.default.contents(atPath: file) else { return nil }
        return try? JSONDecoder().decode(Usage.self, from: data)
    }
}

extension Color {
    init(hex: String) {
        let v = UInt32(hex.dropFirst(), radix: 16) ?? 0xffffff
        self.init(red: Double(v >> 16 & 255) / 255, green: Double(v >> 8 & 255) / 255, blue: Double(v & 255) / 255)
    }
}

/// 위젯 글은 시스템 언어를 따른다.
func L(_ ko: String, _ en: String, _ ja: String) -> String {
    let lang = Locale.preferredLanguages.first ?? "en"
    return lang.hasPrefix("ko") ? ko : lang.hasPrefix("ja") ? ja : en
}

func left(_ to: Date, _ now: Date) -> String {
    let m = max(Int(to.timeIntervalSince(now) / 60), 0)
    let (d, h) = (m / 1440, m / 60 % 24)
    if d > 0 { return L("\(d)일 \(h)시간", "\(d)d \(h)h", "\(d)日\(h)時間") }
    if h > 0 { return L("\(h)시간 \(m % 60)분", "\(h)h \(m % 60)m", "\(h)時間\(m % 60)分") }
    return L("\(m)분", "\(m)m", "\(m)分")
}
