import AppIntents
import WidgetKit

/// 위젯 편집에서 고르는 AI.
struct AIChoice: AppEntity {
    static let typeDisplayRepresentation: TypeDisplayRepresentation = "AI"
    static let defaultQuery = AIQuery()
    let id: String
    let name: String
    var displayRepresentation: DisplayRepresentation { DisplayRepresentation(title: "\(name)") }
    static var auto: AIChoice { AIChoice(id: "", name: L("자동", "Automatic", "自動")) }
}

struct AIQuery: EntityQuery {
    func entities(for ids: [String]) async throws -> [AIChoice] { all().filter { ids.contains($0.id) } }
    func suggestedEntities() async throws -> [AIChoice] { all() }
    func defaultResult() async -> AIChoice? { .auto }
    private func all() -> [AIChoice] { [.auto] + (Usage.load()?.ais ?? []).map { AIChoice(id: $0.id, name: $0.name) } }
}

struct PickAI: WidgetConfigurationIntent {
    static let title: LocalizedStringResource = "AI"
    @Parameter(title: "AI") var ai: AIChoice?
}

struct Entry: TimelineEntry {
    let date: Date
    let usage: Usage?
    var ai: String?
}

/// 남은 시간이 흐르도록 5분마다의 모습을 미리 만들고, 30분 뒤 자료를 다시 읽는다.
private func entries(_ ai: String?) -> Timeline<Entry> {
    let (usage, now) = (Usage.load(), Date())
    let all = (0..<6).map { Entry(date: now + Double($0) * 300, usage: usage, ai: ai) }
    return Timeline(entries: all, policy: .after(now + 1800))
}

struct AIProvider: AppIntentTimelineProvider {
    func placeholder(in context: Context) -> Entry { Entry(date: .now, usage: nil) }
    func snapshot(for pick: PickAI, in context: Context) async -> Entry { Entry(date: .now, usage: Usage.load(), ai: pick.ai?.id) }
    func timeline(for pick: PickAI, in context: Context) async -> Timeline<Entry> { entries(pick.ai?.id) }
}

struct AllProvider: TimelineProvider {
    func placeholder(in context: Context) -> Entry { Entry(date: .now, usage: nil) }
    func getSnapshot(in context: Context, completion: @escaping (Entry) -> Void) { completion(Entry(date: .now, usage: Usage.load())) }
    func getTimeline(in context: Context, completion: @escaping (Timeline<Entry>) -> Void) { completion(entries(nil)) }
}
