---
title: "AudioChannelCoordinateIndex.coordinates_BackFront"
path: /documentation/coreaudiotypes/audiochannelcoordinateindex/coordinates_backfront
url: https://developer.apple.com/documentation/coreaudiotypes/audiochannelcoordinateindex/coordinates_backfront
kind: case
module: Core Audio Types
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+"
---

# AudioChannelCoordinateIndex.coordinates_BackFront

*Case*

For rectangular coordinates, negative is back and positive is front. The units are specified by the `mChannelFlags` field.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+

```swift
case coordinates_BackFront
```

## See Also

### Coordinates

- [`AudioChannelCoordinateIndex.coordinates_DownUp`](coordinates_downup.md) — For rectangular coordinates, negative is below ground level, `0` is ground level, and positive is above ground level. The units are specified by the `mChannelFlags` field.
- [`AudioChannelCoordinateIndex.coordinates_LeftRight`](coordinates_leftright.md) — For rectangular coordinates, negative is left and positive is right. The units are specified by the `mChannelFlags` field of the `AudioChannelDescription` structure.
- [`coordinates_Azimuth`](coordinates_azimuth.md) — For spherical coordinates, `0` is front center, positive is right, negative is left, and measurements are in degrees.
- [`coordinates_Distance`](coordinates_distance.md) — For spherical coordinates, distance is radially from the center. The units are specified by the `mChannelFlags` field of the `AudioChannelDescription` structure.
- [`coordinates_Elevation`](coordinates_elevation.md) — For spherical coordinates, `+90` is zenith, `0` is horizontal, `-90` is nadir, and measurements are in degrees.
