---
title: "CLBeacon"
path: /documentation/corelocation/clbeacon
url: https://developer.apple.com/documentation/corelocation/clbeacon
kind: class
module: Core Location
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.15+"
---

# CLBeacon

*Class*

Information about an observed iBeacon device and its relative distance to a person’s device.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.15+

```swift
class CLBeacon
```

## Mentioned in

- [Turning an iOS device into an iBeacon device](turning-an-ios-device-into-an-ibeacon-device.md)

## Overview

The [`CLBeacon`](clbeacon.md) class represents a beacon that was observed during beacon ranging. You do not create instances of this class directly. The location manager ([`CLLocationManager`](cllocationmanager.md)) object reports observed beacons to its associated delegate object.

The identity of a beacon is defined by its [`uuid`](clbeacon/uuid.md), [`major`](clbeacon/major.md), and [`minor`](clbeacon/minor.md) properties. These values are coded into the beacon itself. For a more thorough description of the meaning of those values, see [`CLBeaconRegion`](clbeaconregion.md).

## Topics

### Getting the beacon identity

- [`uuid`](clbeacon/uuid.md) — The UUID that the observed beacon transmitted.
- [`major`](clbeacon/major.md) — The major value that the observed beacon transmitted.
- [`minor`](clbeacon/minor.md) — The minor value that the observed beacon transmitted.
- [`proximityUUID`](clbeacon/proximityuuid.md) — The proximity ID of the beacon. *(deprecated)*

### Determining the distance to the beacon

- [`proximity`](clbeacon/proximity.md) — The relative distance to the beacon.
- [`CLProximity`](clproximity.md) — Constants that reflect the relative distance to a beacon.
- [`accuracy`](clbeacon/accuracy.md) — The accuracy of the proximity value, measured in meters from the beacon.
- [`rssi`](clbeacon/rssi.md) — The received signal strength of the beacon, measured in decibels.

### Getting the observation timestamp

- [`timestamp`](clbeacon/timestamp.md) — A timestamp representing when the beacon was observed.

### Initializers

- [`init(coder:)`](clbeacon/init(coder_)~4dd5ba.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.

## See Also

### iBeacon

- [Ranging for Beacons](ranging-for-beacons.md) — Configure a device to act as a beacon and to detect surrounding beacons.
- [Determining the proximity to an iBeacon device](determining-the-proximity-to-an-ibeacon-device.md) — Detect beacons and determine the relative distance to them.
- [Turning an iOS device into an iBeacon device](turning-an-ios-device-into-an-ibeacon-device.md) — Broadcast iBeacon signals from an iOS device.
- [`CLCondition`](clcondition-swift.protocol.md) — The abstract base class for all other monitor conditions.
