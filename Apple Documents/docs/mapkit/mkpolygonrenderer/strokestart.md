---
title: "strokeStart"
path: /documentation/mapkit/mkpolygonrenderer/strokestart
url: https://developer.apple.com/documentation/mapkit/mkpolygonrenderer/strokestart
kind: property
module: MapKit
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+"
---

# strokeStart

*Instance Property*

The unit distance along the polygon where the stroke starts.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+

```swift
var strokeStart: CGFloat { get set }
```

## Discussion

Use this property and [`strokeEnd`](strokeend.md) to render a portion of the polygon. Use [`location(atPointIndex:)`](../mkmultipoint/location(atpointindex_)~b6e486.md) to get unit distance locations for point indices along the polygon.

## See Also

### Accessing the stroke

- [`strokeEnd`](strokeend.md) — The unit distance along the polygon where the stroke ends.
