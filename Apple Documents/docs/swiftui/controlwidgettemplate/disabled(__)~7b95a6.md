---
title: "disabled(_:)"
path: /documentation/swiftui/controlwidgettemplate/disabled(_:)
url: https://developer.apple.com/documentation/swiftui/controlwidgettemplate/disabled(_:)
kind: method
module: SwiftUI
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 26.0+, watchOS 26.0+"
---

# disabled(_:)

*Instance Method*

Determines whether people can interact with this control.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 26.0+, watchOS 26.0+

```swift
@MainActor @preconcurrency func disabled(_ disabled: Bool) -> some ControlWidgetTemplate

```

## Parameters

- `disabled`: A Boolean value that determines whether users can interact with this control.

## Discussion

Controls also respect the [`disabled(_:)`](../view/disabled(__)~7b95a6.md) modifier applied to the control’s label. That modifier only disables the label, however. To disable the control overall, apply this modifier to the control template:

```swift
struct GarageDoorOpener: ControlWidget {
    var body: some ControlWidgetConfiguration {
        StaticControlConfiguration(
            kind: "com.myapp.garagedooropener",
            provider: DoorValueProvider()
        ) { door in
            ControlWidgetToggle(...) {
                Label(
                    $0 ? "Open" : "Closed",
                    systemImage: $0 ? "door.open" : "door.closed"
                )
            }
            .disabled(door.isSafetyLockEngaged)
        }
    }
}
```
