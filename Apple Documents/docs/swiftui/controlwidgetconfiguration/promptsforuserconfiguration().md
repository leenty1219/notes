---
title: "promptsForUserConfiguration()"
path: /documentation/swiftui/controlwidgetconfiguration/promptsforuserconfiguration()
url: https://developer.apple.com/documentation/swiftui/controlwidgetconfiguration/promptsforuserconfiguration()
kind: method
module: SwiftUI
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 26.0+, watchOS 26.0+"
---

# promptsForUserConfiguration()

*Instance Method*

Specifies that a control’s configuration UI should be automatically presented after the widget is added.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 26.0+, watchOS 26.0+

```swift
@MainActor @preconcurrency func promptsForUserConfiguration() -> some ControlWidgetConfiguration

```

## Return Value

A control configuration that knows whether the presentation of a configuration UI is preferred.
