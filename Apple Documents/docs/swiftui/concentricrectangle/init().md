---
title: "init()"
path: /documentation/swiftui/concentricrectangle/init()
url: https://developer.apple.com/documentation/swiftui/concentricrectangle/init()
kind: init
module: SwiftUI
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# init()

*Initializer*

Creates a rectangle using the concentric corner style on each corner individually.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
init()
```

## Discussion

The system may calculate a different radius for each corner. This can happen when the rectangle is not centered within the container shape, or the container shape’s corners have different radii.
