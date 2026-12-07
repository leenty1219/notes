---
title: "ColorRenderingMode.nonLinear"
path: /documentation/swiftui/colorrenderingmode/nonlinear
url: https://developer.apple.com/documentation/swiftui/colorrenderingmode/nonlinear
kind: case
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# ColorRenderingMode.nonLinear

*Case*

The non-linear sRGB working color space.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
case nonLinear
```

## Discussion

Color component values outside the range `[0, 1]` produce undefined results. This color space is gamma corrected.

## See Also

### Getting rendering modes

- [`ColorRenderingMode.extendedLinear`](extendedlinear.md) — The extended linear sRGB working color space.
- [`ColorRenderingMode.linear`](linear.md) — The linear sRGB working color space.
