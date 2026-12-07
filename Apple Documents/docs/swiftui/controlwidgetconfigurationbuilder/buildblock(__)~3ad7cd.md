---
title: "buildBlock(_:)"
path: /documentation/swiftui/controlwidgetconfigurationbuilder/buildblock(_:)
url: https://developer.apple.com/documentation/swiftui/controlwidgetconfigurationbuilder/buildblock(_:)
kind: method
module: SwiftUI
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 26.0+, watchOS 26.0+"
---

# buildBlock(_:)

*Type Method*

Passes a single control widget configuration written as a child control through unmodified.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 26.0+, watchOS 26.0+

```swift
@export(implementation) static func buildBlock<Content>(_ content: Content) -> some ControlWidgetConfiguration where Content : ControlWidgetConfiguration

```

## Discussion

An example of a single control widget configuration written as a child view is `{ StaticControlConfiguration(...) }`.
