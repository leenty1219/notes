---
title: "init()"
path: /documentation/swiftui/automaticformstyle/init()
url: https://developer.apple.com/documentation/swiftui/automaticformstyle/init()
kind: init
module: SwiftUI
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# init()

*Initializer*

Creates a default form style.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
nonisolated init()
```

## Discussion

Don’t call this initializer directly. Instead, use the [`automatic`](../formstyle/automatic.md) static variable to create this style:

```swift
Form {
   ...
}
.formStyle(.automatic)
```
