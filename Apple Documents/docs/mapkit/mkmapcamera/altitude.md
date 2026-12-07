---
title: "altitude"
path: /documentation/mapkit/mkmapcamera/altitude
url: https://developer.apple.com/documentation/mapkit/mkmapcamera/altitude
kind: property
module: MapKit
platforms: "iOS 7.0+ (deprecated 27.2), iPadOS 7.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.9+ (deprecated 27.2), tvOS 9.2+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2)"
---

# altitude

*Instance Property*

The altitude above the ground, in meters.

**Availability:** iOS 7.0+ (deprecated 27.2), iPadOS 7.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.9+ (deprecated 27.2), tvOS 9.2+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2)

```swift
var altitude: CLLocationDistance { get set }
```

## Discussion

The value you specify for this property can’t be less than `0`.

Changing this property may also change the maximum pitch for the map. If the current pitch value exceeds the new maximum, the class clamps the [`pitch`](pitch.md) property to the new maximum.

## See Also

### Configuring the viewing angle

- [`centerCoordinate`](centercoordinate.md) — The map coordinate at the center of the map view.
- [`heading`](heading.md) — The heading of the camera (in degrees) relative to true north.
- [`centerCoordinateDistance`](centercoordinatedistance.md) — The distance from the center point of the map to the camera, in meters.
- [`pitch`](pitch.md) — The viewing angle of the camera, in degrees.
