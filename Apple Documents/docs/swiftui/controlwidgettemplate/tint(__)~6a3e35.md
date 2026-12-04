---
title: "tint(_:)"
path: /documentation/swiftui/controlwidgettemplate/tint(_:)
url: https://developer.apple.com/documentation/swiftui/controlwidgettemplate/tint(_:)
kind: method
module: SwiftUI
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 26.0+, watchOS 26.0+"
---

# tint(_:)

*Instance Method*

Sets the tint color within this control template.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 26.0+, watchOS 26.0+

```swift
@MainActor @preconcurrency func tint(_ tint: Color?) -> some ControlWidgetTemplate

```

## Parameters

- `tint`: The tint [`Color`](../color.md) to apply.

## Discussion

Controls don’t respect the [`tint(_:)`](../view/tint(__)~6a3e35.md) modifier when applied to control labels, nor do controls support arbitrary tint shape styles. Instead, define a tint color for your control by applying this modifier to its template:

```swift
struct GarageDoorOpener: ControlWidget {
    var body: some ControlWidgetConfiguration {
        StaticControlConfiguration(...) {
            ControlWidgetToggle(...) {
                Label(
                    $0 ? "Open" : "Closed",
                    systemImage: $0 ? "door.open" : "door.closed"
                )
            }
            .tint(.orange)
        }
    }
}
```
