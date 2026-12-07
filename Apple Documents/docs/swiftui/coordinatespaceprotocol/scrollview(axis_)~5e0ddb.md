---
title: "scrollView(axis:)"
path: /documentation/swiftui/coordinatespaceprotocol/scrollview(axis:)
url: https://developer.apple.com/documentation/swiftui/coordinatespaceprotocol/scrollview(axis:)
kind: method
module: SwiftUI
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# scrollView(axis:)

*Type Method*

The named coordinate space that is added by the system for the innermost containing scroll view that allows scrolling along the provided axis.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
static func scrollView(axis: Axis) -> Self
```

## See Also

### Getting built-in coordinate spaces

- [`immersiveSpace`](immersivespace.md) — The named coordinate space that represents the currently opened [`ImmersiveSpace`](../immersivespace.md) scene. If no immersive space is currently opened, this CoordinateSpace provides the same behavior as the `.global` coordinate space.
- [`global`](global.md) — The global coordinate space at the root of the view hierarchy.
- [`local`](local.md) — The local coordinate space of the current view.
- [`named(_:)`](named(__)~e339c4.md) — Creates a named coordinate space using the given value.
- [`scrollView`](scrollview.md) — The named coordinate space that is added by the system for the innermost containing scroll view.
