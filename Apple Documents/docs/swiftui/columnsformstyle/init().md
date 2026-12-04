---
title: "init()"
path: /documentation/swiftui/columnsformstyle/init()
url: https://developer.apple.com/documentation/swiftui/columnsformstyle/init()
kind: init
module: SwiftUI
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# init()

*Initializer*

A non-scrolling form style with a trailing aligned column of labels next to a leading aligned column of values.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
nonisolated init()
```

## Discussion

Don’t call this initializer directly. Instead, use the [`columns`](../formstyle/columns.md) static variable to create this style:

```swift
Form {
   ...
}
.formStyle(.columns)
```
