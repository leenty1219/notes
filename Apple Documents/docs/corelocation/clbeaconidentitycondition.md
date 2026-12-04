---
title: "CLBeaconIdentityCondition"
path: /documentation/corelocation/clbeaconidentitycondition
url: https://developer.apple.com/documentation/corelocation/clbeaconidentitycondition
kind: class
module: Core Location
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+"
---

# CLBeaconIdentityCondition

*Class*

A condition that describes the identity characteristics of a beacon.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+

```occ
@interface CLBeaconIdentityCondition : CLCondition
```

## Overview

Core Location defines a beacon identity by UUID, and major and minor values. You need to specify the UUID. If you only specify a UUID, the framework treats the major and minor values as wildcards and any beacons with the same UUID satisfy the condition. Similarly, if you specify only a UUID and a major value, the framework treats the minor value as a wildcard and any beacons with the same UUID and major value satisfy the condition.

## Topics

### Creating beacon identity conditions

- [`initWithUUID:`](clbeaconidentitycondition/initwithuuid_~cd41a9.md) — Creates a new beacon identity condition with the identifier you specify.
- [`initWithUUID:major:`](clbeaconidentitycondition/initwithuuid_major_~fe8354.md) — Creates a new beacon identity condition with the identifier and major value you specify.
- [`initWithUUID:major:minor:`](clbeaconidentitycondition/initwithuuid_major_minor_~0592ae.md) — Creates a new beacon identity condition with the identifier, and major and minor values you specify.

### Accessing the beacon’s properties

- [`UUID`](clbeaconidentitycondition/uuid.md) — A universally unique identifier that represent the beacon’s identifier.
- [`major`](clbeaconidentitycondition/major.md) — The most significant value associated with the beacon.
- [`minor`](clbeaconidentitycondition/minor.md) — The least significant value associated with the beacon.

## Relationships

### Inherits From

- [`CLCondition`](clcondition-c.class.md) — The abstract base class that all other conditions derive from.

### Inherited By

- [`CLBeaconIdentityConstraint`](clbeaconidentityconstraint.md) — Identity characteristics that can match one or more beacons. *(deprecated)*

### Conforms To

- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.

## See Also

### iBeacon

- [Ranging for Beacons](ranging-for-beacons.md) — Configure a device to act as a beacon and to detect surrounding beacons.
- [Determining the proximity to an iBeacon device](determining-the-proximity-to-an-ibeacon-device.md) — Detect beacons and determine the relative distance to them.
- [Turning an iOS device into an iBeacon device](turning-an-ios-device-into-an-ibeacon-device.md) — Broadcast iBeacon signals from an iOS device.
- [`CLBeacon`](clbeacon.md) — Information about an observed iBeacon device and its relative distance to a person’s device.
- [`CLCondition`](clcondition-c.class.md) — The abstract base class that all other conditions derive from.
- [`CLCircularGeographicCondition`](clcirculargeographiccondition.md) — A circular geographic condition that a center point and radius define.
