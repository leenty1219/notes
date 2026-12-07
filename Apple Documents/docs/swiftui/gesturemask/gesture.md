---
title: "gesture"
path: /documentation/swiftui/gesturemask/gesture
url: https://developer.apple.com/documentation/swiftui/gesturemask/gesture
kind: property
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# gesture

*Type Property*

Enable the added gesture but disable all gestures in the subview hierarchy.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
static let gesture: GestureMask
```

## See Also

### Getting gesture options

- [`all`](all.md) — Enable both the added gesture as well as all other gestures on the view and its subviews.
- [`subviews`](subviews.md) — Enable all gestures in the subview hierarchy but disable the added gesture.
- [`none`](none.md) — Disable all gestures in the subview hierarchy, including the added gesture.
