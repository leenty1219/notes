---
title: "init(_:)"
path: /documentation/swiftui/anytabcontent/init(_:)
url: https://developer.apple.com/documentation/swiftui/anytabcontent/init(_:)
kind: init
module: SwiftUI
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# init(_:)

*Initializer*

Create an instance that type-erases `tabContent`.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
nonisolated init<T>(_ tabContent: T) where SelectionValue == T.TabValue, T : TabContent
```
