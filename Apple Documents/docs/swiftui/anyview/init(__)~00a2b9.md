---
title: "init(_:)"
path: /documentation/swiftui/anyview/init(_:)
url: https://developer.apple.com/documentation/swiftui/anyview/init(_:)
kind: init
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# init(_:)

*Initializer*

Create an instance that type-erases `view`.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
nonisolated init<V>(_ view: V) where V : View
```

## See Also

### Creating a view

- [`init(erasing:)`](init(erasing_)~b8d4b1.md)
