---
title: "CLProximity"
path: /documentation/corelocation/clproximity
url: https://developer.apple.com/documentation/corelocation/clproximity
kind: enum
module: Core Location
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.15+"
---

# CLProximity

*Enumeration*

Constants that reflect the relative distance to a beacon.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.15+

```swift
enum CLProximity
```

## Topics

### Proximity Values

- [`CLProximity.unknown`](clproximity/unknown.md) — The proximity of the beacon could not be determined.
- [`CLProximity.immediate`](clproximity/immediate.md) — The beacon is in the user’s immediate vicinity.
- [`CLProximity.near`](clproximity/near.md) — The beacon is relatively close to the user.
- [`CLProximity.far`](clproximity/far.md) — The beacon is far away.

### Initializers

- [`init(rawValue:)`](clproximity/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Determining the distance to the beacon

- [`proximity`](clbeacon/proximity.md) — The relative distance to the beacon.
- [`accuracy`](clbeacon/accuracy.md) — The accuracy of the proximity value, measured in meters from the beacon.
- [`rssi`](clbeacon/rssi.md) — The received signal strength of the beacon, measured in decibels.
