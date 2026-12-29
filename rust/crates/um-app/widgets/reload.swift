// 앱이 새 자료를 쓴 뒤 부른다. 앱 묶음의 Contents/MacOS에 있어야 이 앱의 위젯으로 통한다.
import Foundation
import WidgetKit

WidgetCenter.shared.reloadAllTimelines()
RunLoop.main.run(until: Date() + 0.5)
