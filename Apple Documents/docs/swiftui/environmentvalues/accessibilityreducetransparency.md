---
title: "accessibilityReduceTransparency"
path: /documentation/swiftui/environmentvalues/accessibilityreducetransparency
url: https://developer.apple.com/documentation/swiftui/environmentvalues/accessibilityreducetransparency
kind: property
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# accessibilityReduceTransparency

*Instance Property*

Whether the system preference for Reduce Transparency is enabled.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
var accessibilityReduceTransparency: Bool { get }
```

## Discussion

If this property’s value is true, UI (mainly window) backgrounds should not be semi-transparent; they should be opaque.

## See Also

### Improving legibility

- [`legibilityWeight`](legibilityweight.md) — The font weight to apply to text.
- [`LegibilityWeight`](../legibilityweight.md) — The Accessibility Bold Text user setting options.
- [`accessibilityShowButtonShapes`](accessibilityshowbuttonshapes.md) — Whether the system preference for Show Button Shapes is enabled. *(deprecated)*
