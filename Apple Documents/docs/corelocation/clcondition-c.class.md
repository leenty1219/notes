---
title: "CLCondition"
path: /documentation/corelocation/clcondition-c.class
url: https://developer.apple.com/documentation/corelocation/clcondition-c.class
kind: class
module: Core Location
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+"
---

# CLCondition

*Class*

The abstract base class that all other conditions derive from.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+

```occ
@interface CLCondition : NSObject
```

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Inherited By

- [`CLBeaconIdentityCondition`](clbeaconidentitycondition.md) — A condition that describes the identity characteristics of a beacon.
- [`CLCircularGeographicCondition`](clcirculargeographiccondition.md) — A circular geographic condition that a center point and radius define.

### Conforms To

- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.

## See Also

### iBeacon

- [Ranging for Beacons](ranging-for-beacons.md) — Configure a device to act as a beacon and to detect surrounding beacons.
- [Determining the proximity to an iBeacon device](determining-the-proximity-to-an-ibeacon-device.md) — Detect beacons and determine the relative distance to them.
- [Turning an iOS device into an iBeacon device](turning-an-ios-device-into-an-ibeacon-device.md) — Broadcast iBeacon signals from an iOS device.
- [`CLBeacon`](clbeacon.md) — Information about an observed iBeacon device and its relative distance to a person’s device.
- [`CLBeaconIdentityCondition`](clbeaconidentitycondition.md) — A condition that describes the identity characteristics of a beacon.
- [`CLCircularGeographicCondition`](clcirculargeographiccondition.md) — A circular geographic condition that a center point and radius define.
