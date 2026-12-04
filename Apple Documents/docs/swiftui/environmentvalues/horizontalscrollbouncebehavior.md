---
title: "horizontalScrollBounceBehavior"
path: /documentation/swiftui/environmentvalues/horizontalscrollbouncebehavior
url: https://developer.apple.com/documentation/swiftui/environmentvalues/horizontalscrollbouncebehavior
kind: property
module: SwiftUI
platforms: "iOS 16.4+, iPadOS 16.4+, Mac Catalyst 16.4+, macOS 13.3+, tvOS 16.4+, visionOS 1.0+, watchOS 9.4+"
---

# horizontalScrollBounceBehavior

*Instance Property*

The scroll bounce mode for the horizontal axis of scrollable views.

**Availability:** iOS 16.4+, iPadOS 16.4+, Mac Catalyst 16.4+, macOS 13.3+, tvOS 16.4+, visionOS 1.0+, watchOS 9.4+

```swift
var horizontalScrollBounceBehavior: ScrollBounceBehavior { get set }
```

## Discussion

Use the [`scrollBounceBehavior(_:axes:)`](../view/scrollbouncebehavior(__axes_)~5f277d.md) view modifier to set this value in the [`Environment`](../environment.md).

## See Also

### Configuring scroll bounce behavior

- [`scrollBounceBehavior(_:axes:)`](../view/scrollbouncebehavior(__axes_)~5f277d.md) — Configures the bounce behavior of scrollable views along the specified axis.
- [`verticalScrollBounceBehavior`](verticalscrollbouncebehavior.md) — The scroll bounce mode for the vertical axis of scrollable views.
- [`ScrollBounceBehavior`](../scrollbouncebehavior.md) — The ways that a scrollable view can bounce when it reaches the end of its content.
