---
title: "rectangularCoordinates"
path: /documentation/coreaudiotypes/audiochannelflags/rectangularcoordinates
url: https://developer.apple.com/documentation/coreaudiotypes/audiochannelflags/rectangularcoordinates
kind: property
module: Core Audio Types
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+"
---

# rectangularCoordinates

*Type Property*

A flag that indicates the channel uses the speaker position’s cartesian coordinates.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+

```swift
static var rectangularCoordinates: AudioChannelFlags { get }
```

## Discussion

This flag is mutually exclusive with [`sphericalCoordinates`](sphericalcoordinates.md).

## See Also

### Flags

- [`meters`](meters.md) — A flag that indicates that unit values are in meters.
- [`sphericalCoordinates`](sphericalcoordinates.md) — A flag that indicates the channel uses the speaker position’s spherical coordinates.
