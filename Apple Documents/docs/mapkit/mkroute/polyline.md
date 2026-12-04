---
title: "polyline"
path: /documentation/mapkit/mkroute/polyline
url: https://developer.apple.com/documentation/mapkit/mkroute/polyline
kind: property
module: MapKit
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+"
---

# polyline

*Instance Property*

The detailed route geometry.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+

```swift
var polyline: MKPolyline { get }
```

## Discussion

The polyline object in this property reflects the complete path of the route, including all of its steps. You can use the polyline object as an overlay in a map view.

## See Also

### Getting the route geometry

- [`steps`](steps.md) — The array of steps that create the overall route.
- [`MKRoute.Step`](step.md) — One portion of an overall route.
