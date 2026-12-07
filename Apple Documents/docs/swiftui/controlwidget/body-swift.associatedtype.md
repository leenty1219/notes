---
title: "Body"
path: /documentation/swiftui/controlwidget/body-swift.associatedtype
url: https://developer.apple.com/documentation/swiftui/controlwidget/body-swift.associatedtype
kind: associatedtype
module: SwiftUI
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 26.0+, watchOS 26.0+"
---

# Body

*Associated Type*

The type of configuration representing the content of this control.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 26.0+, watchOS 26.0+

```swift
associatedtype Body : ControlWidgetConfiguration
```

## Discussion

When you create a custom control, Swift infers this type from your implementation of the required [`body`](body-swift.property.md) property.
