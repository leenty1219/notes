---
title: "drawsBeforeStartLocation"
path: /documentation/coregraphics/cggradientdrawingoptions/drawsbeforestartlocation
url: https://developer.apple.com/documentation/coregraphics/cggradientdrawingoptions/drawsbeforestartlocation
kind: property
module: Core Graphics
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# drawsBeforeStartLocation

*Type Property*

The fill should extend beyond the starting location. The color that extends beyond the starting point is the solid color defined by the [`CGGradient`](../cggradient.md) object to be at location 0.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
static var drawsBeforeStartLocation: CGGradientDrawingOptions { get }
```

## See Also

### Constants

- [`drawsAfterEndLocation`](drawsafterendlocation.md) — The fill should extend beyond the ending location. The color that extends beyond the ending point is the solid color defined by the [`CGGradient`](../cggradient.md) object to be at location 1.
