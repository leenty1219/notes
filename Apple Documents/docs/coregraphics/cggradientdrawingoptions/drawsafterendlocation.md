---
title: "drawsAfterEndLocation"
path: /documentation/coregraphics/cggradientdrawingoptions/drawsafterendlocation
url: https://developer.apple.com/documentation/coregraphics/cggradientdrawingoptions/drawsafterendlocation
kind: property
module: Core Graphics
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# drawsAfterEndLocation

*Type Property*

The fill should extend beyond the ending location. The color that extends beyond the ending point is the solid color defined by the [`CGGradient`](../cggradient.md) object to be at location 1.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
static var drawsAfterEndLocation: CGGradientDrawingOptions { get }
```

## See Also

### Constants

- [`drawsBeforeStartLocation`](drawsbeforestartlocation.md) — The fill should extend beyond the starting location. The color that extends beyond the starting point is the solid color defined by the [`CGGradient`](../cggradient.md) object to be at location 0.
