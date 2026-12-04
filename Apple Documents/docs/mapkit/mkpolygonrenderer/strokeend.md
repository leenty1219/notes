---
title: "strokeEnd"
path: /documentation/mapkit/mkpolygonrenderer/strokeend
url: https://developer.apple.com/documentation/mapkit/mkpolygonrenderer/strokeend
kind: property
module: MapKit
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+"
---

# strokeEnd

*Instance Property*

The unit distance along the polygon where the stroke ends.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+

```swift
var strokeEnd: CGFloat { get set }
```

## Discussion

Use this property and [`strokeStart`](strokestart.md) to render a portion of the polygon. Use [`location(atPointIndex:)`](../mkmultipoint/location(atpointindex_)~b6e486.md) to get unit distance locations for point indices along the polygon.

## See Also

### Accessing the stroke

- [`strokeStart`](strokestart.md) — The unit distance along the polygon where the stroke starts.
