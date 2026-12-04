---
title: "MapPolyline.ContourStyle"
path: /documentation/mapkit/mappolyline/contourstyle
url: https://developer.apple.com/documentation/mapkit/mappolyline/contourstyle
kind: struct
module: MapKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# MapPolyline.ContourStyle

*Structure*

Values that define how MapKit styles lines to represent the contour of the Earth.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
struct ContourStyle
```

## Topics

### Styles

- [`geodesic`](contourstyle/geodesic.md) — Line segments that follow the contours of the Earth to represent the shortest path between the specified points.
- [`straight`](contourstyle/straight.md) — Straight-line segments between points.

## See Also

### Styling the polyline

- [`stroke(_:lineWidth:)`](../mapcontent/stroke(__linewidth_)~a42702.md) — Applies the given shape style to drawn map overlays using the line width you specify.
- [`stroke(_:style:)`](../mapcontent/stroke(__style_)~d5a032.md) — Applies the given shape style to drawn map overlays using the stroke style you specify.
- [`stroke(lineWidth:)`](../mapcontent/stroke(linewidth_)~53dcda.md) — Applies the given stoke drawn map overlays using the line width you specify.
- [`strokeStyle(style:)`](../mapcontent/strokestyle(style_)~9ddd22.md) — Applies the given stroke style to drawn map overlays.
