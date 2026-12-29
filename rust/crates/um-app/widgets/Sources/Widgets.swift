import SwiftUI
import WidgetKit

// 묶음 하나에는 10개까지만 들어간다.
@main struct UsageWidgets: WidgetBundle {
    var body: some Widget {
        RingWidget()
        AllRingsWidget()
        TrendWidget()
        AllTrendsWidget()
        BarsWidget()
        LimitsWidget()
        ResetWidget()
        MoreWidgets().body
    }
}

struct MoreWidgets: WidgetBundle {
    var body: some Widget {
        ResetsWidget()
        PaceWidget()
        DaysWidget()
        HeatWidget()
        TokensWidget()
        ModelsWidget()
    }
}

struct RingWidget: Widget {
    var body: some WidgetConfiguration {
        AppIntentConfiguration(kind: "ring", intent: PickAI.self, provider: AIProvider()) { RingView(entry: $0) }
            .configurationDisplayName(L("AI 고리", "AI ring", "AIリング")).description(L("AI 하나의 5시간과 주간 한도", "5-hour and weekly limits of one AI", "1つのAIの5時間と週間の上限"))
            .supportedFamilies([.systemSmall])
    }
}

struct AllRingsWidget: Widget {
    var body: some WidgetConfiguration {
        StaticConfiguration(kind: "rings", provider: AllProvider()) { AllRingsView(entry: $0) }
            .configurationDisplayName(L("모든 AI 고리", "All AI rings", "すべてのAIリング")).description(L("모든 AI의 한도를 한눈에", "Limits of every AI at a glance", "すべてのAIの上限を一目で"))
            .supportedFamilies([.systemMedium, .systemLarge])
    }
}

struct TrendWidget: Widget {
    var body: some WidgetConfiguration {
        AppIntentConfiguration(kind: "trend", intent: PickAI.self, provider: AIProvider()) { TrendView(entry: $0) }
            .configurationDisplayName(L("사용 추이", "Trend", "使用推移")).description(L("AI 하나의 지금 %와 지난 흐름", "Current % and recent trend of one AI", "1つのAIの現在の%と推移"))
            .supportedFamilies([.systemSmall, .systemMedium, .systemLarge])
    }
}

struct AllTrendsWidget: Widget {
    var body: some WidgetConfiguration {
        StaticConfiguration(kind: "trends", provider: AllProvider()) { AllTrendsView(entry: $0) }
            .configurationDisplayName(L("모든 AI 추이", "All AI trends", "すべてのAIの推移")).description(L("모든 AI의 흐름을 한 그래프에", "Every AI in one chart", "すべてのAIを1つのグラフに"))
            .supportedFamilies([.systemMedium, .systemLarge])
    }
}

struct BarsWidget: Widget {
    var body: some WidgetConfiguration {
        StaticConfiguration(kind: "bars", provider: AllProvider()) { BarsView(entry: $0) }
            .configurationDisplayName(L("모든 AI 막대", "All AI bars", "すべてのAIのバー")).description(L("모든 AI의 %를 막대로", "Every AI as a bar with %", "すべてのAIの%をバーで"))
            .supportedFamilies([.systemSmall, .systemMedium])
    }
}

struct LimitsWidget: Widget {
    var body: some WidgetConfiguration {
        AppIntentConfiguration(kind: "limits", intent: PickAI.self, provider: AIProvider()) { LimitsView(entry: $0) }
            .configurationDisplayName(L("한도 모두", "All limits", "すべての上限")).description(L("AI 하나의 5시간, 주간, 모델별 한도", "5-hour, weekly and model limits of one AI", "1つのAIの5時間、週間、モデル別の上限"))
            .supportedFamilies([.systemSmall, .systemMedium])
    }
}

struct ResetWidget: Widget {
    var body: some WidgetConfiguration {
        AppIntentConfiguration(kind: "reset", intent: PickAI.self, provider: AIProvider()) { ResetView(entry: $0) }
            .configurationDisplayName(L("다음 초기화", "Next reset", "次のリセット")).description(L("AI 하나에서 가장 먼저 풀리는 한도", "The next limit to reset for one AI", "1つのAIで最初にリセットされる上限"))
            .supportedFamilies([.systemSmall])
    }
}

struct ResetsWidget: Widget {
    var body: some WidgetConfiguration {
        StaticConfiguration(kind: "resets", provider: AllProvider()) { ResetsView(entry: $0) }
            .configurationDisplayName(L("초기화 차례", "Upcoming resets", "リセット順")).description(L("모든 AI의 한도를 먼저 풀리는 차례로", "Limits of every AI, soonest reset first", "すべてのAIの上限をリセットが早い順に"))
            .supportedFamilies([.systemMedium, .systemLarge])
    }
}

struct PaceWidget: Widget {
    var body: some WidgetConfiguration {
        AppIntentConfiguration(kind: "pace", intent: PickAI.self, provider: AIProvider()) { PaceView(entry: $0) }
            .configurationDisplayName(L("소진 예상", "Pace", "消費ペース")).description(L("주간 한도의 빠르기와 지금 속도의 소진 시각", "Weekly pace and when the limit runs out", "週間のペースと使い切る時刻"))
            .supportedFamilies([.systemSmall, .systemMedium])
    }
}

struct DaysWidget: Widget {
    var body: some WidgetConfiguration {
        AppIntentConfiguration(kind: "days", intent: PickAI.self, provider: AIProvider()) { DaysView(entry: $0) }
            .configurationDisplayName(L("하루 사용량", "Daily use", "1日の使用量")).description(L("지난 7일 동안 날마다 쓴 주간 한도", "Weekly limit used each day", "毎日使った週間の上限"))
            .supportedFamilies([.systemSmall, .systemMedium])
    }
}

struct HeatWidget: Widget {
    var body: some WidgetConfiguration {
        AppIntentConfiguration(kind: "heat", intent: PickAI.self, provider: AIProvider()) { HeatView(entry: $0) }
            .configurationDisplayName(L("시간대 지도", "Hour map", "時間帯マップ")).description(L("지난 4주 동안 요일과 시간마다 쓴 정도", "Use by weekday and hour over 4 weeks", "4週間の曜日と時間ごとの使用量"))
            .supportedFamilies([.systemMedium, .systemLarge])
    }
}

struct TokensWidget: Widget {
    var body: some WidgetConfiguration {
        StaticConfiguration(kind: "tokens", provider: AllProvider()) { TokensView(entry: $0) }
            .configurationDisplayName(L("토큰 7일", "Tokens, 7 days", "トークン7日")).description(L("날마다 쓴 토큰", "Tokens used each day", "毎日使ったトークン"))
            .supportedFamilies([.systemSmall, .systemMedium])
    }
}

struct ModelsWidget: Widget {
    var body: some WidgetConfiguration {
        StaticConfiguration(kind: "models", provider: AllProvider()) { ModelsView(entry: $0) }
            .configurationDisplayName(L("모델별 토큰", "Tokens by model", "モデル別トークン")).description(L("지난 7일 동안 모델마다 쓴 토큰", "Tokens per model over 7 days", "7日間のモデル別トークン"))
            .supportedFamilies([.systemSmall, .systemMedium])
    }
}

