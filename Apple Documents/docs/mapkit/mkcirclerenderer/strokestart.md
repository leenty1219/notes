---
title: "strokeStart"
path: /documentation/mapkit/mkcirclerenderer/strokestart
url: https://developer.apple.com/documentation/mapkit/mkcirclerenderer/strokestart
kind: property
module: MapKit
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+"
---

# strokeStart

*Instance Property*

The unit distance along the circle where the stroke starts.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+

```swift
var strokeStart: CGFloat { get set }
```

## Discussion

Use this property and [`strokeEnd`](strokeend.md) to render a portion of the line. As a unit distance, [`strokeStart`](strokestart.md) must be a value between 0 and 1. A unit distance of 0 represents the top of the circle and the stroke draws in a clockwise direction.

## See Also

### Accessing the stroke

- [`strokeEnd`](strokeend.md) — The unit distance along the circle where the stroke ends.
