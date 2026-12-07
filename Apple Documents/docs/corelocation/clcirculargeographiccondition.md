---
title: "CLCircularGeographicCondition"
path: /documentation/corelocation/clcirculargeographiccondition
url: https://developer.apple.com/documentation/corelocation/clcirculargeographiccondition
kind: class
module: Core Location
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+"
---

# CLCircularGeographicCondition

*Class*

A circular geographic condition that a center point and radius define.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+

```occ
@interface CLCircularGeographicCondition : CLCondition
```

## Mentioned in

- [Monitoring the user’s proximity to geographic regions](monitoring-the-user-s-proximity-to-geographic-regions.md)

## Overview

Use `CLCircularGeographicCondition` to monitor events that occur in a circular geographic condition that you describe.

## Topics

### Creating a circular geographic condition

- [`initWithCenter:radius:`](clcirculargeographiccondition/initwithcenter_radius_~d9bfaf.md) — Creates a new circular geographic condition with the center point and radius you provide.

### Instance properties

- [`center`](clcirculargeographiccondition/center.md) — The center of the circular geographic condition.
- [`radius`](clcirculargeographiccondition/radius.md) — The radius of the circular geographic condition.

## Relationships

### Inherits From

- [`CLCondition`](clcondition-c.class.md) — The abstract base class that all other conditions derive from.

### Conforms To

- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.

## See Also

### iBeacon

- [Ranging for Beacons](ranging-for-beacons.md) — Configure a device to act as a beacon and to detect surrounding beacons.
- [Determining the proximity to an iBeacon device](determining-the-proximity-to-an-ibeacon-device.md) — Detect beacons and determine the relative distance to them.
- [Turning an iOS device into an iBeacon device](turning-an-ios-device-into-an-ibeacon-device.md) — Broadcast iBeacon signals from an iOS device.
- [`CLBeacon`](clbeacon.md) — Information about an observed iBeacon device and its relative distance to a person’s device.
- [`CLCondition`](clcondition-c.class.md) — The abstract base class that all other conditions derive from.
- [`CLBeaconIdentityCondition`](clbeaconidentitycondition.md) — A condition that describes the identity characteristics of a beacon.
