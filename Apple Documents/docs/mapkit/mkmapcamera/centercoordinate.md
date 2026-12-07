---
title: "centerCoordinate"
path: /documentation/mapkit/mkmapcamera/centercoordinate
url: https://developer.apple.com/documentation/mapkit/mkmapcamera/centercoordinate
kind: property
module: MapKit
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+"
---

# centerCoordinate

*Instance Property*

The map coordinate at the center of the map view.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+

```swift
var centerCoordinate: CLLocationCoordinate2D { get set }
```

## Discussion

This point represents the coordinate on which the framework centers the map. When the camera pitch is `0`, this property also corresponds to the geographic position of the camera. Changing the pitch to a nonzero value moves the camera, but doesn’t affect this property.

## See Also

### Configuring the viewing angle

- [`heading`](heading.md) — The heading of the camera (in degrees) relative to true north.
- [`centerCoordinateDistance`](centercoordinatedistance.md) — The distance from the center point of the map to the camera, in meters.
- [`pitch`](pitch.md) — The viewing angle of the camera, in degrees.
- [`altitude`](altitude.md) — The altitude above the ground, in meters. *(deprecated)*
