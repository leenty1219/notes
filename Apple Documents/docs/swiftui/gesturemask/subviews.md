---
title: "subviews"
path: /documentation/swiftui/gesturemask/subviews
url: https://developer.apple.com/documentation/swiftui/gesturemask/subviews
kind: property
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# subviews

*Type Property*

Enable all gestures in the subview hierarchy but disable the added gesture.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
static let subviews: GestureMask
```

## See Also

### Getting gesture options

- [`all`](all.md) — Enable both the added gesture as well as all other gestures on the view and its subviews.
- [`gesture`](gesture.md) — Enable the added gesture but disable all gestures in the subview hierarchy.
- [`none`](none.md) — Disable all gestures in the subview hierarchy, including the added gesture.
