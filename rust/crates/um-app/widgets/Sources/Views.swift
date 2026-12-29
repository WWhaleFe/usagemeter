import Charts
import SwiftUI
import WidgetKit

/// 자료가 없을 때의 안내까지 맡는 바깥 틀.
struct Frame<Content: View>: View {
    let entry: Entry
    @ViewBuilder let content: (Usage) -> Content
    var body: some View {
        Group {
            if let u = entry.usage, !u.ais.isEmpty { content(u) } else { Note(L("UsageMeter를 켜 주세요", "Open UsageMeter", "UsageMeterを開いてください")) }
        }
        .containerBackground(.background, for: .widget)
    }
}

struct Note: View {
    let text: String
    init(_ text: String) { self.text = text }
    var body: some View { Text(text).font(.callout).foregroundStyle(.secondary).multilineTextAlignment(.center).frame(maxWidth: .infinity, maxHeight: .infinity) }
}

struct Title: View {
    let text: String
    var trailing: String? = nil
    var body: some View {
        HStack(alignment: .firstTextBaseline) {
            Text(text).font(.subheadline.weight(.semibold)).lineLimit(1)
            Spacer(minLength: 4)
            if let trailing { Text(trailing).font(.subheadline.weight(.semibold)).monospacedDigit().foregroundStyle(.secondary).lineLimit(1) }
        }
    }
}

struct Meter: View {
    let value: Double
    let color: Color
    var mark: Double? = nil
    var body: some View {
        GeometryReader { g in
            ZStack(alignment: .leading) {
                Capsule().fill(.quaternary)
                Capsule().fill(color).frame(width: value > 0 ? max(g.size.width * value / 100, g.size.height) : 0).widgetAccentable()
            }
            .overlay(alignment: .leading) {
                if let mark { Capsule().fill(.primary).frame(width: 2, height: 14).offset(x: min(max(g.size.width * mark / 100 - 1, 0), g.size.width - 2)) }
            }
        }
        .frame(height: 6)
    }
}

/// 바깥 고리 = 대표 한도, 안쪽 고리 = 주간 한도.
struct Rings: View {
    let usage: Usage
    let ai: Usage.AI
    var line: Double = 9
    var body: some View {
        GeometryReader { g in
            let size = min(g.size.width, g.size.height)
            let main = ai.main?.used ?? 0
            ZStack {
                ring(main, usage.color(ai, main), line).padding(line / 2)
                if ai.main?.kind == "five", let w = ai.weekly { ring(w.used, usage.color(ai, w.used).opacity(0.6), line * 0.6).padding(line * 1.7) }
                Text(ai.failed || ai.main == nil ? "-" : "\(Int(usage.shown(main).rounded()))").font(.system(size: size * 0.27, weight: .semibold, design: .rounded)).monospacedDigit()
            }
            .frame(width: size, height: size).frame(maxWidth: .infinity, maxHeight: .infinity)
        }
    }
    private func ring(_ used: Double, _ color: Color, _ w: Double) -> some View {
        ZStack {
            Circle().stroke(.quaternary, lineWidth: w)
            Circle().trim(from: 0, to: usage.shown(used) / 100).stroke(color, style: StrokeStyle(lineWidth: w, lineCap: .round)).rotationEffect(.degrees(-90)).widgetAccentable()
        }
    }
}

struct RingView: View {
    let entry: Entry
    var body: some View {
        Frame(entry: entry) { u in
            if let a = u.find(entry.ai) {
                VStack(spacing: 6) {
                    Rings(usage: u, ai: a, line: 11)
                    Text(a.name).font(.subheadline.weight(.semibold)).lineLimit(1)
                    if let r = a.main?.reset { Text(left(r, entry.date)).font(.caption).monospacedDigit().foregroundStyle(.secondary) }
                }
            }
        }
    }
}

struct AllRingsView: View {
    let entry: Entry
    @Environment(\.widgetFamily) private var family
    var body: some View {
        Frame(entry: entry) { u in
            let ais = Array(u.ais.prefix(family == .systemMedium ? 4 : 9))
            let columns = family == .systemMedium ? max(ais.count, 1) : ais.count > 4 ? 3 : 2
            let rows = stride(from: 0, to: ais.count, by: columns).map { Array(ais[$0..<min($0 + columns, ais.count)]) }
            VStack(spacing: 12) {
                ForEach(rows.indices, id: \.self) { i in
                    HStack(spacing: 12) {
                        ForEach(rows[i]) { a in
                            VStack(spacing: 6) {
                                Rings(usage: u, ai: a, line: family == .systemMedium ? 7 : 9)
                                Text(a.name).font(.caption.weight(.semibold)).lineLimit(1)
                                if let r = a.main?.reset { Text(left(r, entry.date)).font(.caption).monospacedDigit().foregroundStyle(.secondary).lineLimit(1).minimumScaleFactor(0.85) }
                            }
                        }
                        // 마지막 줄이 덜 찼을 때 고리 크기를 윗줄과 맞춘다.
                        ForEach(rows[i].count..<columns, id: \.self) { _ in Color.clear }
                    }
                }
            }
        }
    }
}

/// 추이 선. 여러 AI를 겹쳐 그린다.
struct Plot: View {
    let usage: Usage
    let ais: [Usage.AI]
    let axes: Bool
    var body: some View {
        Chart {
            ForEach(ais) { a in
                ForEach(a.trend.indices, id: \.self) { i in
                    LineMark(x: .value("t", Date(timeIntervalSince1970: a.trend[i][0])), y: .value("%", usage.shown(a.trend[i][1])), series: .value("AI", a.id))
                }
                .foregroundStyle(a.tint).lineStyle(StrokeStyle(lineWidth: 2, lineJoin: .round))
            }
        }
        .chartYScale(domain: 0...100).chartXScale(domain: Date(timeIntervalSince1970: usage.since)...Date(timeIntervalSince1970: usage.at)).chartLegend(.hidden)
        .chartYAxis { AxisMarks(position: .leading, values: [0, 50, 100]) { v in AxisGridLine(); if axes { AxisValueLabel { Text("\(v.as(Int.self) ?? 0)%") } } } }
        .chartXAxis { if axes { AxisMarks(values: .automatic(desiredCount: 4)) { _ in AxisValueLabel(format: usage.hours > 24 ? .dateTime.month(.defaultDigits).day() : .dateTime.hour()) } } }
        .widgetAccentable()
    }
}

struct TrendView: View {
    let entry: Entry
    @Environment(\.widgetFamily) private var family
    var body: some View {
        Frame(entry: entry) { u in
            if let a = u.find(entry.ai) {
                VStack(alignment: .leading, spacing: 6) {
                    Title(text: a.name, trailing: family == .systemSmall ? nil : a.main?.reset.map { left($0, entry.date) })
                    Text(a.failed ? "-" : a.main.map { u.percent($0.used) } ?? "-").font(.system(.title, design: .rounded).weight(.semibold)).monospacedDigit()
                    Plot(usage: u, ais: [a], axes: family != .systemSmall)
                }
            }
        }
    }
}

struct AllTrendsView: View {
    let entry: Entry
    var body: some View {
        Frame(entry: entry) { u in
            VStack(alignment: .leading, spacing: 8) {
                HStack(spacing: 12) {
                    ForEach(u.ais.prefix(5)) { a in
                        HStack(spacing: 4) {
                            Circle().fill(a.tint).frame(width: 7, height: 7)
                            Text("\(a.name) \(a.failed ? "-" : a.main.map { u.percent($0.used) } ?? "-")").monospacedDigit().lineLimit(1)
                        }
                    }
                }
                .font(.caption.weight(.semibold)).minimumScaleFactor(0.8)
                Plot(usage: u, ais: u.ais, axes: true)
            }
        }
    }
}

struct Line: View {
    let name: String
    let note: String?
    let value: String
    let meter: Double?
    let color: Color
    var body: some View {
        VStack(spacing: 4) {
            HStack(spacing: 6) {
                if meter == nil { Circle().fill(color).frame(width: 7, height: 7) }
                Text(name).lineLimit(1)
                Spacer(minLength: 4)
                if let note { Text(note).foregroundStyle(.secondary).lineLimit(1) }
                Text(value).fontWeight(.semibold).lineLimit(1).fixedSize()
            }
            .font(.caption).monospacedDigit()
            if let meter { Meter(value: meter, color: color) }
        }
    }
}

struct BarsView: View {
    let entry: Entry
    @Environment(\.widgetFamily) private var family
    var body: some View {
        Frame(entry: entry) { u in
            let small = family == .systemSmall
            VStack(spacing: 0) {
                ForEach(u.ais.prefix(4)) { a in
                    let used = a.main?.used ?? 0
                    Line(name: a.name, note: small ? nil : a.main?.reset.map { left($0, entry.date) }, value: a.failed || a.main == nil ? "-" : u.percent(used), meter: a.failed ? 0 : u.shown(used), color: u.color(a, used)).frame(maxHeight: .infinity)
                }
            }
        }
    }
}

struct LimitsView: View {
    let entry: Entry
    @Environment(\.widgetFamily) private var family
    var body: some View {
        Frame(entry: entry) { u in
            if let a = u.find(entry.ai) {
                VStack(alignment: .leading, spacing: 0) {
                    Title(text: a.name)
                    ForEach(Array(a.limits.prefix(3).enumerated()), id: \.offset) { _, l in
                        Line(name: l.label, note: family == .systemSmall ? nil : l.reset.map { left($0, entry.date) }, value: u.percent(l.used), meter: u.shown(l.used), color: u.color(a, l.used)).frame(maxHeight: .infinity)
                    }
                }
            }
        }
    }
}

struct ResetView: View {
    let entry: Entry
    var body: some View {
        Frame(entry: entry) { u in
            if let a = u.find(entry.ai) {
                let next = a.limits.filter { ($0.reset ?? .distantPast) > entry.date }.min { $0.reset! < $1.reset! }
                VStack(alignment: .leading, spacing: 4) {
                    Title(text: a.name)
                    Spacer(minLength: 0)
                    if let l = next, let r = l.reset {
                        Text(L("\(l.label) 초기화까지", "\(l.label) resets in", "\(l.label)のリセットまで")).font(.caption).foregroundStyle(.secondary).lineLimit(1)
                        Text(left(r, entry.date)).font(.system(.title2, design: .rounded).weight(.semibold)).monospacedDigit().lineLimit(1).minimumScaleFactor(0.7)
                        Text(r, format: r.timeIntervalSince(entry.date) > 86400 ? .dateTime.month().day().hour() : .dateTime.hour().minute()).font(.caption).foregroundStyle(.secondary)
                    } else { Note(L("아직 없음", "No data yet", "まだありません")) }
                }
                .frame(maxWidth: .infinity, alignment: .leading)
            }
        }
    }
}

struct ResetsView: View {
    let entry: Entry
    @Environment(\.widgetFamily) private var family
    var body: some View {
        Frame(entry: entry) { u in
            let all = u.ais.flatMap { a in a.limits.compactMap { l in l.reset.map { (a, l, $0) } } }.filter { $0.2 > entry.date }.sorted { $0.2 < $1.2 }
            let n = family == .systemLarge ? 11 : 4
            VStack(alignment: .leading, spacing: 0) {
                Title(text: L("초기화 차례", "Upcoming resets", "リセット順"))
                ForEach(Array(all.prefix(n).enumerated()), id: \.offset) { _, x in
                    Line(name: "\(x.0.name) \(x.1.label)", note: nil, value: left(x.2, entry.date), meter: nil, color: x.0.tint).frame(maxHeight: .infinity)
                }
            }
        }
    }
}

/// 지난 시간에 견줘 주간 한도를 얼마나 썼는지와 지금 속도의 소진 시각.
struct PaceView: View {
    let entry: Entry
    @Environment(\.widgetFamily) private var family
    var body: some View {
        Frame(entry: entry) { u in
            if let a = u.find(entry.ai) {
                VStack(alignment: .leading, spacing: 4) {
                    Title(text: a.name)
                    Spacer(minLength: 0)
                    if let w = a.weekly, let r = w.reset, !a.failed {
                        let gone = min(max(1 - r.timeIntervalSince(entry.date) / 3600 / w.window, 0), 1) * 100
                        let gap = Int((gone - w.used).rounded())
                        Text(L("주간 페이스", "Weekly pace", "週間ペース")).font(.caption).foregroundStyle(.secondary)
                        Text(gap == 0 ? L("딱 맞음", "Right on pace", "ちょうど") : gap > 0 ? L("\(gap)% 여유", "\(gap)% to spare", "\(gap)%の余裕") : L("\(-gap)% 빠름", "\(-gap)% too fast", "\(-gap)%速い"))
                            .font(.system(.title2, design: .rounded).weight(.semibold)).monospacedDigit().lineLimit(1).minimumScaleFactor(0.7)
                        Meter(value: u.shown(w.used), color: u.color(a, w.used), mark: u.shown(gone)).padding(.vertical, 6)
                        if let five = a.limits.first(where: { $0.kind == "five" }), let p = a.pace {
                            Text(family == .systemSmall ? p : "\(five.label), \(p)").font(.caption).foregroundStyle(.secondary).lineLimit(1)
                        }
                    } else { Note(L("아직 없음", "No data yet", "まだありません")) }
                }
                .frame(maxWidth: .infinity, alignment: .leading)
            }
        }
    }
}

/// 하루마다의 막대. 오늘만 색을 준다.
struct DayBars: View {
    let bars: [Usage.Bar]
    let color: Color
    let texts: Bool
    var body: some View {
        let most = max(bars.map(\.value).max() ?? 0, 0.0001)
        HStack(alignment: .bottom, spacing: texts ? 8 : 4) {
            ForEach(bars.indices, id: \.self) { i in
                let today = i == bars.count - 1
                VStack(spacing: 4) {
                    GeometryReader { g in
                        VStack(spacing: 2) {
                            Spacer(minLength: 0)
                            if texts && bars[i].value > 0 { Text(bars[i].text).font(.caption).monospacedDigit().foregroundStyle(today ? .primary : .secondary).fixedSize() }
                            RoundedRectangle(cornerRadius: 3).fill(today ? AnyShapeStyle(color) : AnyShapeStyle(.tertiary)).frame(height: max((g.size.height - (texts ? 18 : 0)) * bars[i].value / most, 2)).widgetAccentable(today)
                        }
                        .frame(width: g.size.width)
                    }
                    Text(bars[i].day).font(.caption).foregroundStyle(today ? .primary : .secondary)
                }
            }
        }
    }
}

struct DaysView: View {
    let entry: Entry
    @Environment(\.widgetFamily) private var family
    var body: some View {
        Frame(entry: entry) { u in
            if let a = u.find(entry.ai) {
                VStack(alignment: .leading, spacing: 8) {
                    Title(text: family == .systemSmall ? a.name : L("\(a.name) 하루 사용량", "\(a.name) daily use", "\(a.name) 1日の使用量"), trailing: family == .systemSmall ? a.days.last?.text : nil)
                    if a.days.contains(where: { $0.value > 0 }) { DayBars(bars: a.days, color: a.tint, texts: family != .systemSmall) } else { Note(L("아직 없음", "No data yet", "まだありません")) }
                }
            }
        }
    }
}

struct HeatView: View {
    let entry: Entry
    var body: some View {
        Frame(entry: entry) { u in
            if let a = u.find(entry.ai) {
                VStack(alignment: .leading, spacing: 8) {
                    Title(text: L("\(a.name) 시간대", "\(a.name) by hour", "\(a.name) 時間帯"), trailing: L("4주", "4 weeks", "4週間"))
                    if a.heat.contains(where: { $0.contains { $0 > 0 } }) { grid(a) } else { Note(L("아직 없음", "No data yet", "まだありません")) }
                }
            }
        }
    }
    private func grid(_ a: Usage.AI) -> some View {
        let names = Calendar.current.veryShortWeekdaySymbols
        return VStack(spacing: 2) {
            ForEach(a.heat.indices, id: \.self) { d in
                HStack(spacing: 2) {
                    Text(names[d % 7]).font(.caption).foregroundStyle(.secondary).minimumScaleFactor(0.8).frame(width: 18, alignment: .leading)
                    ForEach(a.heat[d].indices, id: \.self) { h in
                        let v = a.heat[d][h]
                        RoundedRectangle(cornerRadius: 2).fill(v > 0 ? AnyShapeStyle(a.tint.opacity(0.15 + 0.85 * v)) : AnyShapeStyle(.quaternary))
                    }
                }
                .frame(maxHeight: .infinity)
            }
            HStack(spacing: 0) {
                Color.clear.frame(width: 20, height: 1)
                ForEach([0, 6, 12, 18], id: \.self) { Text("\($0)").font(.caption).monospacedDigit().foregroundStyle(.secondary).frame(maxWidth: .infinity, alignment: .leading) }
            }
        }
    }
}

private let logsOff = L("앱 설정에서 로컬 기록 읽기를 켜 주세요", "Turn on local logs in the app settings", "アプリの設定でローカル記録の読み取りをオンにしてください")

struct TokensView: View {
    let entry: Entry
    @Environment(\.widgetFamily) private var family
    var body: some View {
        Frame(entry: entry) { u in
            VStack(alignment: .leading, spacing: 8) {
                Title(text: L("토큰, 7일", "Tokens, 7 days", "トークン、7日"), trailing: family == .systemSmall ? u.tokens?.last?.text : nil)
                if let t = u.tokens { DayBars(bars: t, color: .accentColor, texts: family != .systemSmall) } else { Note(logsOff) }
            }
        }
    }
}

struct ModelsView: View {
    let entry: Entry
    @Environment(\.widgetFamily) private var family
    var body: some View {
        Frame(entry: entry) { u in
            VStack(alignment: .leading, spacing: 0) {
                Title(text: L("모델별 토큰, 7일", "Tokens by model, 7 days", "モデル別トークン、7日"))
                if let m = u.models {
                    if m.isEmpty { Note(L("아직 없음", "No data yet", "まだありません")) }
                    ForEach(Array(m.prefix(3).enumerated()), id: \.offset) { _, x in
                        Line(name: x.name, note: family == .systemSmall ? nil : x.text, value: "\(Int((x.share * 100).rounded()))%", meter: x.share * 100, color: .accentColor).frame(maxHeight: .infinity)
                    }
                } else { Note(logsOff) }
            }
        }
    }
}
