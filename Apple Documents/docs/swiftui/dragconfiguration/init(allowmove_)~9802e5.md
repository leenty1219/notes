---
title: "init(allowMove:)"
path: /documentation/swiftui/dragconfiguration/init(allowmove:)
url: https://developer.apple.com/documentation/swiftui/dragconfiguration/init(allowmove:)
kind: init
module: SwiftUI
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+"
---

# init(allowMove:)

*Initializer*

Creates a drag configuration that can support drag-to-move in addition to drag-to-copy.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+

```swift
init(allowMove: Bool)
```

## Discussion

iOS supports drag-to-move operations only within an application. On macOS, an item can be dragged to move both within the app and to other apps.
