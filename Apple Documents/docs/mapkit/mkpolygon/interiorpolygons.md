---
title: "interiorPolygons"
path: /documentation/mapkit/mkpolygon/interiorpolygons
url: https://developer.apple.com/documentation/mapkit/mkpolygon/interiorpolygons
kind: property
module: MapKit
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+"
---

# interiorPolygons

*Instance Property*

The array of polygons that nest inside the enclosing polygon.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+

```swift
var interiorPolygons: [MKPolygon]? { get }
```

## Discussion

When the screen renders a polygon, the renderer masks the area that any interior polygons occupy so they aren’t part of the polygon.
