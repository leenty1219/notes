---
title: "sphericalCoordinates"
path: /documentation/coreaudiotypes/audiochannelflags/sphericalcoordinates
url: https://developer.apple.com/documentation/coreaudiotypes/audiochannelflags/sphericalcoordinates
kind: property
module: Core Audio Types
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+"
---

# sphericalCoordinates

*Type Property*

A flag that indicates the channel uses the speaker position’s spherical coordinates.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+

```swift
static var sphericalCoordinates: AudioChannelFlags { get }
```

## Discussion

This flag is mutually exclusive with [`rectangularCoordinates`](rectangularcoordinates.md).

## See Also

### Flags

- [`meters`](meters.md) — A flag that indicates that unit values are in meters.
- [`rectangularCoordinates`](rectangularcoordinates.md) — A flag that indicates the channel uses the speaker position’s cartesian coordinates.
