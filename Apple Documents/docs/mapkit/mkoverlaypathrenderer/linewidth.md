---
title: "lineWidth"
path: /documentation/mapkit/mkoverlaypathrenderer/linewidth
url: https://developer.apple.com/documentation/mapkit/mkoverlaypathrenderer/linewidth
kind: property
module: MapKit
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+"
---

# lineWidth

*Instance Property*

The stroke width to use for the path.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+

```swift
var lineWidth: CGFloat { get set }
```

## Discussion

The default value of this property is `0`.

## See Also

### Accessing the drawing attributes

- [`fillColor`](fillcolor.md) — The fill color to use for the path.
- [`strokeColor`](strokecolor.md) — The stroke color to use for the path.
- [`lineJoin`](linejoin.md) — The line join style to apply to the corners of the path.
- [`lineCap`](linecap.md) — The line cap style to apply to the open ends of the path.
- [`miterLimit`](miterlimit.md) — The limiting value that helps avoid spikes at junctions between connected line segments.
- [`lineDashPhase`](linedashphase.md) — The offset (in points) at which to start drawing the dash pattern.
- [`lineDashPattern`](linedashpattern.md) — An array of numbers specifying the dash pattern to use for the path.
