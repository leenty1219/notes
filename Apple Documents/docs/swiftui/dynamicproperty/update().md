---
title: "update()"
path: /documentation/swiftui/dynamicproperty/update()
url: https://developer.apple.com/documentation/swiftui/dynamicproperty/update()
kind: method
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# update()

*Instance Method*

Updates the underlying value of the stored value.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
mutating func update()
```

## Discussion

SwiftUI calls this function before rendering a view’s [`body`](../view/body-8kl5o.md) to ensure the view has the most recent value.

## Default Implementations

### DynamicProperty Implementations

- [`update()`](update()-9fxv4.md) — Updates the underlying value of the stored value.
