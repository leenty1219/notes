---
title: "layoutDirection"
path: /documentation/swiftui/environmentvalues/layoutdirection
url: https://developer.apple.com/documentation/swiftui/environmentvalues/layoutdirection
kind: property
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# layoutDirection

*Instance Property*

The layout direction associated with the current environment.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
var layoutDirection: LayoutDirection { get set }
```

## Discussion

Use this value to determine or set whether the environment uses a left-to-right or right-to-left direction.

## See Also

### Setting a layout direction

- [`layoutDirectionBehavior(_:)`](../view/layoutdirectionbehavior(__)~1aff29.md) — Sets the behavior of this view for different layout directions.
- [`LayoutDirectionBehavior`](../layoutdirectionbehavior.md) — A description of what should happen when the layout direction changes.
- [`LayoutDirection`](../layoutdirection.md) — A direction in which SwiftUI can lay out content.
- [`LayoutRotationUnaryLayout`](../layoutrotationunarylayout.md) — A layout that rotates the space containing a view.
