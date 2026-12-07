---
title: "ColorRenderingMode.extendedLinear"
path: /documentation/swiftui/colorrenderingmode/extendedlinear
url: https://developer.apple.com/documentation/swiftui/colorrenderingmode/extendedlinear
kind: case
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# ColorRenderingMode.extendedLinear

*Case*

The extended linear sRGB working color space.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
case extendedLinear
```

## Discussion

Color component values outside the range `[0, 1]` are preserved. This color space isn’t gamma corrected.

## See Also

### Getting rendering modes

- [`ColorRenderingMode.linear`](linear.md) — The linear sRGB working color space.
- [`ColorRenderingMode.nonLinear`](nonlinear.md) — The non-linear sRGB working color space.
