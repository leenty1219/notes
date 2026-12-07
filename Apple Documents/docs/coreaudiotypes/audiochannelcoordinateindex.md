---
title: "AudioChannelCoordinateIndex"
path: /documentation/coreaudiotypes/audiochannelcoordinateindex
url: https://developer.apple.com/documentation/coreaudiotypes/audiochannelcoordinateindex
kind: enum
module: Core Audio Types
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.0+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+"
---

# AudioChannelCoordinateIndex

*Enumeration*

Indexes the fields of the `mCoordinates` array in an [`AudioChannelDescription`](audiochanneldescription.md) structure.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.0+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+

```swift
enum AudioChannelCoordinateIndex
```

## Topics

### Coordinates

- [`AudioChannelCoordinateIndex.coordinates_BackFront`](audiochannelcoordinateindex/coordinates_backfront.md) — For rectangular coordinates, negative is back and positive is front. The units are specified by the `mChannelFlags` field.
- [`AudioChannelCoordinateIndex.coordinates_DownUp`](audiochannelcoordinateindex/coordinates_downup.md) — For rectangular coordinates, negative is below ground level, `0` is ground level, and positive is above ground level. The units are specified by the `mChannelFlags` field.
- [`AudioChannelCoordinateIndex.coordinates_LeftRight`](audiochannelcoordinateindex/coordinates_leftright.md) — For rectangular coordinates, negative is left and positive is right. The units are specified by the `mChannelFlags` field of the `AudioChannelDescription` structure.
- [`coordinates_Azimuth`](audiochannelcoordinateindex/coordinates_azimuth.md) — For spherical coordinates, `0` is front center, positive is right, negative is left, and measurements are in degrees.
- [`coordinates_Distance`](audiochannelcoordinateindex/coordinates_distance.md) — For spherical coordinates, distance is radially from the center. The units are specified by the `mChannelFlags` field of the `AudioChannelDescription` structure.
- [`coordinates_Elevation`](audiochannelcoordinateindex/coordinates_elevation.md) — For spherical coordinates, `+90` is zenith, `0` is horizontal, `-90` is nadir, and measurements are in degrees.

### Initializers

- [`init(rawValue:)`](audiochannelcoordinateindex/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Coordinates

- [`coordinates_Azimuth`](audiochannelcoordinateindex/coordinates_azimuth.md) — For spherical coordinates, `0` is front center, positive is right, negative is left, and measurements are in degrees.
- [`coordinates_Distance`](audiochannelcoordinateindex/coordinates_distance.md) — For spherical coordinates, distance is radially from the center. The units are specified by the `mChannelFlags` field of the `AudioChannelDescription` structure.
- [`coordinates_Elevation`](audiochannelcoordinateindex/coordinates_elevation.md) — For spherical coordinates, `+90` is zenith, `0` is horizontal, `-90` is nadir, and measurements are in degrees.
