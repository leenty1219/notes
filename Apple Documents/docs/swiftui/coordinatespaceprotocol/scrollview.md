---
title: "scrollView"
path: /documentation/swiftui/coordinatespaceprotocol/scrollview
url: https://developer.apple.com/documentation/swiftui/coordinatespaceprotocol/scrollview
kind: property
module: SwiftUI
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# scrollView

*Type Property*

The named coordinate space that is added by the system for the innermost containing scroll view.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
static var scrollView: NamedCoordinateSpace { get }
```

## See Also

### Getting built-in coordinate spaces

- [`immersiveSpace`](immersivespace.md) — The named coordinate space that represents the currently opened [`ImmersiveSpace`](../immersivespace.md) scene. If no immersive space is currently opened, this CoordinateSpace provides the same behavior as the `.global` coordinate space.
- [`global`](global.md) — The global coordinate space at the root of the view hierarchy.
- [`local`](local.md) — The local coordinate space of the current view.
- [`named(_:)`](named(__)~e339c4.md) — Creates a named coordinate space using the given value.
- [`scrollView(axis:)`](scrollview(axis_)~5e0ddb.md) — The named coordinate space that is added by the system for the innermost containing scroll view that allows scrolling along the provided axis.
