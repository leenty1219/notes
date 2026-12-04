---
title: "CLCondition"
path: /documentation/corelocation/clcondition-swift.protocol
url: https://developer.apple.com/documentation/corelocation/clcondition-swift.protocol
kind: protocol
module: Core Location
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+"
---

# CLCondition

*Protocol*

The abstract base class for all other monitor conditions.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+

```swift
protocol CLCondition : Decodable, Encodable, Sendable
```

## Relationships

### Inherits From

- [`Decodable`](../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

### Conforming Types

- [`CLMonitor.BeaconIdentityCondition`](clmonitor-2r51v/beaconidentitycondition.md) — A condition that describes the characteristics of a beacon.
- [`CLMonitor.CircularGeographicCondition`](clmonitor-2r51v/circulargeographiccondition.md) — A condition that describes a circular geographic area that a center point and radius define.

## See Also

### iBeacon

- [Ranging for Beacons](ranging-for-beacons.md) — Configure a device to act as a beacon and to detect surrounding beacons.
- [Determining the proximity to an iBeacon device](determining-the-proximity-to-an-ibeacon-device.md) — Detect beacons and determine the relative distance to them.
- [Turning an iOS device into an iBeacon device](turning-an-ios-device-into-an-ibeacon-device.md) — Broadcast iBeacon signals from an iOS device.
- [`CLBeacon`](clbeacon.md) — Information about an observed iBeacon device and its relative distance to a person’s device.
