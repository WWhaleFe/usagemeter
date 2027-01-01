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
    var body: some View { Text(text).font(.system(size: 12)).foregroundStyle(.secondary).multilineTextAlignment(.center).frame(maxWidth: .infinity, maxHeight: .infinity) }
}

/// 위젯 13종이 함께 쓰는 글자 크기. 맥의 `.caption`은 10pt라 한글이 작아 직접 정한다.
extension Font {
    static let head = Font.system(size: 13, weight: .semibold)
    static let label = Font.system(size: 12)
    static let strong = Font.system(size: 12, weight: .semibold)
    /// 그래프 눈금과 요일.
    static let tick = Font.system(size: 11)
    static let big = Font.system(size: 26, weight: .semibold, design: .rounded)
}

/// 모든 위젯의 머리줄. AI 하나를 보는 위젯은 앞에 그 AI의 색 점을 둔다.
struct Head: View {
    let text: String
    var tint: Color? = nil
    var trailing: String? = nil
    var body: some View {
        HStack(spacing: 6) {
            if let tint { Dot(color: tint) }
            Text(text).font(.head).lineLimit(1)
            Spacer(minLength: 4)
            if let trailing { Text(trailing).font(.label).monospacedDigit().foregroundStyle(.secondary).lineLimit(1) }
        }
        .frame(height: 16)
    }
}

struct Dot: View {
    let color: Color
    var body: some View { Circle().fill(color).frame(width: 8, height: 8).widgetAccentable() }
}

/// 줄을 위아래 끝까지 고르게 벌린다. 두 줄 이하면 위로 모은다.
struct Rows<Data: RandomAccessCollection, Row: View>: View {
    let data: Data
    @ViewBuilder let row: (Data.Element) -> Row
    var body: some View {
        VStack(spacing: 0) {
            ForEach(Array(data.enumerated()), id: \.offset) { i, x in
                if i > 0 { if data.count > 2 { Spacer(minLength: 4) } else { Color.clear.frame(height: 16) } }
                row(x)
            }
            if data.count < 3 { Spacer(minLength: 0) }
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

/// 이름과 값 아래에 막대를 둔 한 줄.
struct Line: View {
    let name: String
    var note: String? = nil
    let value: String
    let meter: Double
    let color: Color
    var body: some View {
        VStack(spacing: 5) {
            HStack(spacing: 8) {
                Text(name).font(.label).lineLimit(1)
                Spacer(minLength: 0)
                if let note { Text(note).font(.label).foregroundStyle(.secondary).lineLimit(1) }
                // 값의 자리를 고정해 앞의 시간이 줄마다 흔들리지 않게 한다.
                Text(value).font(.strong).lineLimit(1).frame(minWidth: note == nil ? nil : 34, alignment: .trailing)
            }
            .monospacedDigit().frame(height: 15)
            Meter(value: meter, color: color)
        }
    }
}

extension Usage {
    func text(_ a: AI) -> String { a.failed ? "-" : a.main.map { percent($0.used) } ?? "-" }
    func line(_ a: AI, _ l: Limit?, name: String, now: Date, note: Bool) -> Line {
        let dead = a.failed || l == nil
        return Line(name: name, note: note ? l?.reset.map { left($0, now) } ?? "" : nil, value: dead ? "-" : percent(l!.used), meter: dead ? 0 : shown(l!.used), color: color(a, l?.used ?? 0))
    }
}

/// 바깥 고리 = 대표 한도, 안쪽 고리 = 주간 한도.
struct Rings: View {
    let usage: Usage
    let ai: Usage.AI
    let size: Double
    var body: some View {
        let main = ai.main?.used ?? 0
        let line = size * 0.1
        ZStack {
            ring(main, usage.color(ai, main), line).padding(line / 2)
            if ai.main?.kind == "five", let w = ai.weekly { ring(w.used, usage.color(ai, w.used).opacity(0.6), line * 0.6).padding(line * 1.7) }
            Text(ai.failed || ai.main == nil ? "-" : "\(Int(usage.shown(main).rounded()))").font(.system(size: size * 0.27, weight: .semibold, design: .rounded)).monospacedDigit()
        }
        .frame(width: size, height: size)
    }
    private func ring(_ used: Double, _ color: Color, _ w: Double) -> some View {
        ZStack {
            Circle().stroke(.quaternary, lineWidth: w)
            Circle().trim(from: 0, to: usage.shown(used) / 100).stroke(color, style: StrokeStyle(lineWidth: w, lineCap: .round)).rotationEffect(.degrees(-90)).widgetAccentable()
        }
    }
}

/// 고리, 이름, 남은 시간. 시간이 없는 AI도 같은 자리를 비워 두어 고리 높이가 어긋나지 않는다.
struct RingCell: View {
    let usage: Usage
    let ai: Usage.AI
    let size: Double
    let now: Date
    var body: some View {
        VStack(spacing: 0) {
            Rings(usage: usage, ai: ai, size: size)
            Text(ai.name).font(.strong).lineLimit(1).frame(height: 15).padding(.top, 7)
            Text(ai.main?.reset.map { left($0, now) } ?? " ").font(.tick).monospacedDigit().foregroundStyle(.secondary).lineLimit(1).minimumScaleFactor(0.85).frame(height: 14).padding(.top, 1)
        }
        .frame(maxWidth: .infinity)
    }
}

struct RingView: View {
    let entry: Entry
    var body: some View {
        Frame(entry: entry) { u in
            if let a = u.find(entry.ai) { RingCell(usage: u, ai: a, size: 94, now: entry.date) }
        }
    }
}

struct AllRingsView: View {
    let entry: Entry
    @Environment(\.widgetFamily) private var family
    var body: some View {
        Frame(entry: entry) { u in
            let medium = family == .systemMedium
            let ais = Array(u.ais.prefix(medium ? 4 : 9))
            let columns = medium ? max(ais.count, 1) : ais.count > 4 ? 3 : min(ais.count, 2)
            let rows = stride(from: 0, to: ais.count, by: columns).map { Array(ais[$0..<min($0 + columns, ais.count)]) }
            let size: Double = medium ? (columns > 3 ? 70 : 88) : columns == 3 ? 62 : 108
            VStack(spacing: columns == 3 ? 12 : 22) {
                ForEach(rows.indices, id: \.self) { i in
                    HStack(spacing: 8) {
                        ForEach(rows[i]) { RingCell(usage: u, ai: $0, size: size, now: entry.date) }
                        ForEach(rows[i].count..<columns, id: \.self) { _ in Color.clear.frame(height: 1) }
                    }
                }
            }
            .frame(maxHeight: .infinity)
        }
    }
}

/// 추이 선. AI 하나면 아래를 옅게 채우고, 여럿이면 선만 겹친다. 눈금은 오른쪽에 두어 큰 숫자와 부딪히지 않게 한다.
struct Plot: View {
    let usage: Usage
    let ais: [Usage.AI]
    let axes: Bool
    /// 폭이 좁으면 시각을 두 개만 적는다.
    var narrow = false
    private var ticks: [Date] {
        (narrow ? [0.2, 0.8] : [0.15, 0.5, 0.85]).map { Date(timeIntervalSince1970: ((usage.since + (usage.at - usage.since) * $0) / 3600).rounded() * 3600) }
    }
    var body: some View {
        Chart {
            ForEach(ais) { a in
                ForEach(a.trend.indices, id: \.self) { i in
                    let (t, v) = (Date(timeIntervalSince1970: a.trend[i][0]), usage.shown(a.trend[i][1]))
                    if ais.count == 1 {
                        AreaMark(x: .value("t", t), y: .value("%", v), stacking: .unstacked).foregroundStyle(LinearGradient(colors: [a.tint.opacity(0.35), a.tint.opacity(0.06)], startPoint: .top, endPoint: .bottom))
                    }
                    LineMark(x: .value("t", t), y: .value("%", v), series: .value("AI", a.id)).foregroundStyle(a.tint)
                }
                .lineStyle(StrokeStyle(lineWidth: ais.count == 1 ? 2 : 1.75, lineJoin: .round))
            }
        }
        .chartYScale(domain: 0...100, range: .plotDimension(padding: 1)).chartXScale(domain: Date(timeIntervalSince1970: usage.since)...Date(timeIntervalSince1970: usage.at)).chartLegend(.hidden)
        .chartYAxis { AxisMarks(position: .trailing, values: [0, 50, 100]) { v in AxisGridLine().foregroundStyle(Color.primary.opacity(0.12)); if axes { AxisValueLabel { Text("\(v.as(Int.self) ?? 0)").font(.tick).monospacedDigit() } } } }
        .chartXAxis { if axes { AxisMarks(values: ticks) { _ in AxisValueLabel(format: usage.hours > 24 ? .dateTime.month(.defaultDigits).day() : .dateTime.hour(), collisionResolution: .greedy).font(.tick) } } }
        .widgetAccentable()
    }
}

struct TrendView: View {
    let entry: Entry
    @Environment(\.widgetFamily) private var family
    var body: some View {
        Frame(entry: entry) { u in
            if let a = u.find(entry.ai) {
                let reset = a.main?.reset.map { left($0, entry.date) }
                let value = Text(u.text(a)).font(.big).monospacedDigit().frame(height: 30)
                switch family {
                case .systemSmall:
                    VStack(alignment: .leading, spacing: 0) {
                        Head(text: a.name, tint: a.tint)
                        value.padding(.top, 4)
                        Plot(usage: u, ais: [a], axes: false).padding(.top, 8)
                    }
                case .systemMedium:
                    HStack(spacing: 16) {
                        VStack(alignment: .leading, spacing: 0) {
                            Head(text: a.name, tint: a.tint)
                            Spacer(minLength: 0)
                            value
                            Text(a.main?.label ?? "").font(.label).foregroundStyle(.secondary).padding(.top, 2)
                            Text(reset ?? " ").font(.label).monospacedDigit().foregroundStyle(.secondary).lineLimit(1).padding(.top, 1)
                        }
                        .frame(width: 80)
                        Plot(usage: u, ais: [a], axes: true, narrow: true)
                    }
                default:
                    VStack(alignment: .leading, spacing: 0) {
                        Head(text: a.name, tint: a.tint, trailing: reset)
                        value.padding(.top, 4)
                        Plot(usage: u, ais: [a], axes: true).padding(.top, 10)
                        VStack(spacing: 10) {
                            ForEach(Array(a.limits.prefix(3).enumerated()), id: \.offset) { _, l in u.line(a, l, name: l.label, now: entry.date, note: true) }
                        }
                        .padding(.top, 14)
                    }
                }
            }
        }
    }
}

struct AllTrendsView: View {
    let entry: Entry
    @Environment(\.widgetFamily) private var family
    var body: some View {
        Frame(entry: entry) { u in
            if family == .systemMedium {
                HStack(spacing: 16) {
                    Rows(data: u.ais.prefix(5)) { a in
                        HStack(spacing: 6) {
                            Dot(color: a.tint)
                            Text(a.name).font(.label).lineLimit(1)
                            Spacer(minLength: 0)
                            Text(u.text(a)).font(.strong).monospacedDigit().fixedSize()
                        }
                        .frame(height: 16)
                    }
                    .frame(width: 98).padding(.vertical, 6)
                    Plot(usage: u, ais: u.ais, axes: true, narrow: true)
                }
            } else {
                VStack(spacing: 0) {
                    Head(text: L("사용 추이", "Trend", "使用推移"), trailing: u.hours > 24 ? L("\(u.hours / 24)일", "\(u.hours / 24) days", "\(u.hours / 24)日") : L("\(u.hours)시간", "\(u.hours) hours", "\(u.hours)時間"))
                    Plot(usage: u, ais: u.ais, axes: true).padding(.top, 10)
                    VStack(spacing: 8) {
                        ForEach(u.ais.prefix(5)) { a in
                            HStack(spacing: 6) {
                                Dot(color: a.tint)
                                Text(a.name).font(.label).lineLimit(1)
                                Spacer(minLength: 0)
                                Text(a.main?.reset.map { left($0, entry.date) } ?? "").font(.label).foregroundStyle(.secondary)
                                Text(u.text(a)).font(.strong).frame(minWidth: 38, alignment: .trailing)
                            }
                            .monospacedDigit().frame(height: 16)
                        }
                    }
                    .padding(.top, 14)
                }
            }
        }
    }
}

struct BarsView: View {
    let entry: Entry
    @Environment(\.widgetFamily) private var family
    var body: some View {
        Frame(entry: entry) { u in
            Rows(data: u.ais.prefix(4)) { a in u.line(a, a.main, name: a.name, now: entry.date, note: family != .systemSmall) }
        }
    }
}

struct LimitsView: View {
    let entry: Entry
    @Environment(\.widgetFamily) private var family
    var body: some View {
        Frame(entry: entry) { u in
            if let a = u.find(entry.ai) {
                VStack(spacing: 11) {
                    Head(text: a.name, tint: a.tint)
                    Rows(data: a.limits.prefix(3)) { l in u.line(a, l, name: l.label, now: entry.date, note: family != .systemSmall) }
                }
            }
        }
    }
}

/// 작은 설명, 큰 값, 막대, 덧붙임 글. "다음 초기화"와 "소진 예상"이 함께 쓴다.
struct Figure: View {
    let caption: String
    let value: String
    let meter: Double
    let color: Color
    var mark: Double? = nil
    let note: String
    var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            Text(caption).font(.label).foregroundStyle(.secondary).lineLimit(1).frame(height: 15)
            Text(value).font(.system(size: 22, weight: .semibold, design: .rounded)).monospacedDigit().lineLimit(1).minimumScaleFactor(0.7).frame(height: 28)
            Meter(value: meter, color: color, mark: mark).padding(.top, 10)
            Text(note).font(.label).monospacedDigit().foregroundStyle(.secondary).lineLimit(1).frame(height: 15).padding(.top, 10)
        }
        .frame(maxWidth: .infinity, alignment: .leading)
    }
}

struct ResetView: View {
    let entry: Entry
    var body: some View {
        Frame(entry: entry) { u in
            if let a = u.find(entry.ai) {
                let next = a.limits.filter { ($0.reset ?? .distantPast) > entry.date }.min { $0.reset! < $1.reset! }
                VStack(alignment: .leading, spacing: 0) {
                    Head(text: a.name, tint: a.tint)
                    if let l = next, let r = l.reset {
                        Spacer(minLength: 0)
                        // 막대는 초기화까지 남은 시간이다.
                        Figure(caption: L("\(l.label) 초기화까지", "\(l.label) resets in", "\(l.label)のリセットまで"), value: left(r, entry.date), meter: min(r.timeIntervalSince(entry.date) / 36 / max(l.window, 1), 100), color: a.tint,
                               note: r.formatted(r.timeIntervalSince(entry.date) > 86400 ? .dateTime.month().day().hour() : .dateTime.hour().minute()))
                    } else { Note(L("아직 없음", "No data yet", "まだありません")) }
                }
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
            let large = family == .systemLarge
            VStack(spacing: large ? 6 : 11) {
                Head(text: L("초기화 차례", "Upcoming resets", "リセット順"))
                if all.isEmpty { Note(L("아직 없음", "No data yet", "まだありません")) }
                VStack(spacing: 0) {
                    ForEach(Array(all.prefix(large ? 9 : 4).enumerated()), id: \.offset) { i, x in
                        if i > 0 && large { Divider().padding(.leading, 14) }
                        HStack(spacing: 6) {
                            Dot(color: x.0.tint)
                            Text(x.0.name).font(.strong)
                            Text(x.1.label).font(.label).foregroundStyle(.secondary).lineLimit(1)
                            Spacer(minLength: 4)
                            Text(left(x.2, entry.date)).font(.label).monospacedDigit().fixedSize()
                        }
                        .frame(maxHeight: 34)
                    }
                    Spacer(minLength: 0)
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
                VStack(alignment: .leading, spacing: 0) {
                    Head(text: a.name, tint: a.tint, trailing: family == .systemSmall ? nil : L("소진 예상", "Pace", "消費ペース"))
                    if let w = a.weekly ?? a.limits.first(where: { $0.window > 6 }), let r = w.reset, !a.failed {
                        let gone = min(max(1 - r.timeIntervalSince(entry.date) / 3600 / w.window, 0), 1) * 100
                        let gap = Int((gone - w.used).rounded())
                        let five = a.limits.first { $0.kind == "five" && $0.window <= 6 }
                        Spacer(minLength: 0)
                        HStack(spacing: 24) {
                            Figure(caption: w.window == 168 ? L("주간 페이스", "Weekly pace", "週間ペース") : L("\(w.label) 페이스", "\(w.label) pace", "\(w.label)ペース"),
                                   value: gap == 0 ? L("딱 맞음", "Right on pace", "ちょうど") : gap > 0 ? L("\(gap)% 여유", "\(gap)% to spare", "\(gap)%の余裕") : L("\(-gap)% 빠름", "\(-gap)% too fast", "\(-gap)%速い"),
                                   meter: u.shown(w.used), color: u.color(a, w.used), mark: u.shown(gone),
                                   note: family == .systemSmall ? five.flatMap { f in a.pace.map { L("\(f.label) 한도, \($0)", "\(f.label): \($0)", "\(f.label)、\($0)") } } ?? left(r, entry.date) : left(r, entry.date))
                            if family != .systemSmall, let five, let p = a.pace {
                                Figure(caption: L("\(five.label) 한도", "\(five.label) limit", "\(five.label)の上限"), value: p, meter: u.shown(five.used), color: u.color(a, five.used), note: five.reset.map { left($0, entry.date) } ?? " ")
                            }
                        }
                    } else { Note(L("아직 없음", "No data yet", "まだありません")) }
                }
            }
        }
    }
}

/// 하루마다의 막대. 오늘만 또렷하게 칠한다.
struct DayBars: View {
    let bars: [Usage.Bar]
    let color: Color
    let texts: Bool
    var body: some View {
        let most = max(bars.map(\.value).max() ?? 0, 0.0001)
        HStack(alignment: .bottom, spacing: texts ? 10 : 5) {
            ForEach(bars.indices, id: \.self) { i in
                let today = i == bars.count - 1
                VStack(spacing: 4) {
                    GeometryReader { g in
                        VStack(spacing: 3) {
                            if texts && (today || bars[i].value > 0) { Text(bars[i].text).font(.tick).monospacedDigit().foregroundStyle(today ? .primary : .secondary).fixedSize().frame(height: 13) }
                            RoundedRectangle(cornerRadius: 4, style: .continuous).fill(color.opacity(today ? 1 : 0.35)).frame(height: max((g.size.height - (texts ? 16 : 0)) * bars[i].value / most, 3)).widgetAccentable(today)
                        }
                        .frame(width: g.size.width, height: g.size.height, alignment: .bottom)
                    }
                    Text(bars[i].day).font(.tick).foregroundStyle(today ? .primary : .secondary).frame(height: 13)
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
                VStack(spacing: 10) {
                    Head(text: a.name, tint: a.tint, trailing: family == .systemSmall ? a.days.last?.text : L("하루 사용량", "Daily use", "1日の使用量"))
                    if a.days.contains(where: { $0.value > 0 }) { DayBars(bars: a.days, color: a.tint, texts: family != .systemSmall) } else { Note(L("아직 없음", "No data yet", "まだありません")) }
                }
            }
        }
    }
}

struct HeatView: View {
    let entry: Entry
    @Environment(\.widgetFamily) private var family
    private let gap = 2.0
    var body: some View {
        Frame(entry: entry) { u in
            if let a = u.find(entry.ai) {
                VStack(spacing: 10) {
                    Head(text: a.name, tint: a.tint, trailing: L("시간대, 4주", "By hour, 4 weeks", "時間帯、4週間"))
                    if a.heat.contains(where: { $0.contains { $0 > 0 } }) {
                        // 큰 크기는 칸을 길게 늘이지 않고, 위에 시간마다의 합을 같은 열에 맞춰 세운다.
                        if family == .systemLarge { hours(a).frame(maxHeight: .infinity) }
                        grid(a).frame(height: family == .systemLarge ? 164 : nil)
                    } else { Note(L("아직 없음", "No data yet", "まだありません")) }
                }
            }
        }
    }
    private func hours(_ a: Usage.AI) -> some View {
        let sums = (0..<24).map { h in a.heat.reduce(0) { $0 + ($1.indices.contains(h) ? $1[h] : 0) } }
        let most = max(sums.max() ?? 0, 0.0001)
        return GeometryReader { g in
            HStack(alignment: .bottom, spacing: gap) {
                Color.clear.frame(width: 18)
                ForEach(sums.indices, id: \.self) { h in
                    RoundedRectangle(cornerRadius: 2).fill(a.tint.opacity(sums[h] == most ? 1 : 0.45)).frame(height: max(g.size.height * sums[h] / most, 2)).frame(maxHeight: .infinity, alignment: .bottom)
                }
            }
        }
    }
    private func grid(_ a: Usage.AI) -> some View {
        let names = Calendar.current.veryShortWeekdaySymbols
        return VStack(spacing: gap) {
            ForEach(a.heat.indices, id: \.self) { d in
                HStack(spacing: gap) {
                    Text(names[d % 7]).font(.tick).foregroundStyle(.secondary).minimumScaleFactor(0.8).frame(width: 18, alignment: .leading)
                    ForEach(a.heat[d].indices, id: \.self) { h in
                        let v = a.heat[d][h]
                        RoundedRectangle(cornerRadius: 2).fill(v > 0 ? AnyShapeStyle(a.tint.opacity(0.2 + 0.8 * v)) : AnyShapeStyle(.quaternary.opacity(0.6)))
                    }
                }
                .frame(maxHeight: .infinity)
            }
            HStack(spacing: 0) {
                Color.clear.frame(width: 18 + gap, height: 1)
                ForEach([0, 6, 12, 18], id: \.self) { Text("\($0)").font(.tick).monospacedDigit().foregroundStyle(.secondary).frame(maxWidth: .infinity, alignment: .leading) }
            }
            .frame(height: 14)
        }
    }
}

private let logsOff = L("앱 설정에서 로컬 기록 읽기를 켜 주세요", "Turn on local logs in the app settings", "アプリの設定でローカル記録の読み取りをオンにしてください")

struct TokensView: View {
    let entry: Entry
    @Environment(\.widgetFamily) private var family
    var body: some View {
        Frame(entry: entry) { u in
            VStack(spacing: 10) {
                Head(text: L("토큰", "Tokens", "トークン"), trailing: family == .systemSmall ? u.tokens?.last?.text : L("7일", "7 days", "7日"))
                // 여러 AI의 합이라 어느 AI의 색도 쓰지 않는다.
                if let t = u.tokens { DayBars(bars: t, color: .primary, texts: family != .systemSmall) } else { Note(logsOff) }
            }
        }
    }
}

struct ModelsView: View {
    let entry: Entry
    @Environment(\.widgetFamily) private var family
    var body: some View {
        Frame(entry: entry) { u in
            VStack(spacing: 11) {
                Head(text: L("모델별 토큰", "Tokens by model", "モデル別トークン"), trailing: family == .systemSmall ? nil : L("7일", "7 days", "7日"))
                if let m = u.models {
                    if m.isEmpty { Note(L("아직 없음", "No data yet", "まだありません")) } else {
                        Rows(data: m.prefix(3)) { x in
                            Line(name: family == .systemSmall && x.name.hasPrefix("Claude ") ? String(x.name.dropFirst(7)) : x.name, note: family == .systemSmall ? nil : x.text, value: "\(Int((x.share * 100).rounded()))%", meter: x.share * 100, color: tint(u, x.name))
                        }
                    }
                } else { Note(logsOff) }
            }
        }
    }
    /// 모델을 만든 AI의 색.
    private func tint(_ u: Usage, _ model: String) -> Color {
        let id = ["Claude": "claude", "GPT": "codex", "Gemini": "gemini", "Grok": "grok"].first { model.lowercased().hasPrefix($0.key.lowercased()) }?.value
        return u.ais.first { $0.id == id }?.tint ?? .secondary
    }
}
