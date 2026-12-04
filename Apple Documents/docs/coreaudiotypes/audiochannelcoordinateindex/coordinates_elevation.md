---
title: "coordinates_Elevation"
path: /documentation/coreaudiotypes/audiochannelcoordinateindex/coordinates_elevation
url: https://developer.apple.com/documentation/coreaudiotypes/audiochannelcoordinateindex/coordinates_elevation
kind: property
module: Core Audio Types
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+"
---

# coordinates_Elevation

*Type Property*

For spherical coordinates, `+90` is zenith, `0` is horizontal, `-90` is nadir, and measurements are in degrees.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+

```swift
static var coordinates_Elevation: AudioChannelCoordinateIndex { get }
```

## See Also

### Coordinates

- [`AudioChannelCoordinateIndex`](../audiochannelcoordinateindex.md) — Indexes the fields of the `mCoordinates` array in an [`AudioChannelDescription`](../audiochanneldescription.md) structure.
- [`coordinates_Azimuth`](coordinates_azimuth.md) — For spherical coordinates, `0` is front center, positive is right, negative is left, and measurements are in degrees.
- [`coordinates_Distance`](coordinates_distance.md) — For spherical coordinates, distance is radially from the center. The units are specified by the `mChannelFlags` field of the `AudioChannelDescription` structure.
