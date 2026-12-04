---
title: "legibilityWeight"
path: /documentation/swiftui/environmentvalues/legibilityweight
url: https://developer.apple.com/documentation/swiftui/environmentvalues/legibilityweight
kind: property
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# legibilityWeight

*Instance Property*

The font weight to apply to text.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
var legibilityWeight: LegibilityWeight? { get set }
```

## Discussion

This value reflects the value of the Bold Text display setting found in the Accessibility settings.

## See Also

### Improving legibility

- [`accessibilityReduceTransparency`](accessibilityreducetransparency.md) — Whether the system preference for Reduce Transparency is enabled.
- [`LegibilityWeight`](../legibilityweight.md) — The Accessibility Bold Text user setting options.
- [`accessibilityShowButtonShapes`](accessibilityshowbuttonshapes.md) — Whether the system preference for Show Button Shapes is enabled. *(deprecated)*
