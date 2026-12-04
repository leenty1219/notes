---
title: "CLBeaconRegion"
path: /documentation/corelocation/clbeaconregion
url: https://developer.apple.com/documentation/corelocation/clbeaconregion
kind: class
module: Core Location
platforms: "iOS 7.0+ (deprecated 27.2), iPadOS 7.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.15+ (deprecated 27.2)"
---

# CLBeaconRegion

*Class*

A region for detecting the presence of iBeacon devices.

**Availability:** iOS 7.0+ (deprecated 27.2), iPadOS 7.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.15+ (deprecated 27.2)

```swift
class CLBeaconRegion
```

## Mentioned in

- [Turning an iOS device into an iBeacon device](turning-an-ios-device-into-an-ibeacon-device.md)
- [Determining the proximity to an iBeacon device](determining-the-proximity-to-an-ibeacon-device.md)

## Overview

A [`CLBeaconRegion`](clbeaconregion.md) object defines a region that you use to detect Bluetooth beacons conforming to the iBeacon specification. In contrast to a [`CLCircularRegion`](clcircularregion.md) that centers on a geographic location, a [`CLBeaconRegion`](clbeaconregion.md) focuses on an iBeacon with specific identifying characteristics, which you provide. When a matching device comes in range, Core Location notifies your app.

You monitor beacon regions in two ways. To detect when a beacon is in range, use the [`startMonitoring(for:)`](cllocationmanager/startmonitoring(for_)~e7d7cf.md) method of your location manager object. After detecting a beacon, call the [`startRangingBeacons(in:)`](cllocationmanager/startrangingbeacons(in_)~e1a88e.md) method to determine the relative distance to that beacon.

When detecting an iBeacon, you need to specify the [`proximityUUID`](clbeaconregion/proximityuuid.md), [`major`](clbeaconregion/major.md), and [`minor`](clbeaconregion/minor.md) values that you programmed into the beacon hardware. You use the values to identify your beacons uniquely, and you can specify a subset of values to detect multiple beacons. The [`proximityUUID`](clbeaconregion/proximityuuid.md) property is typically the same for all of the beacons in your installation. Use the [`major`](clbeaconregion/major.md) and [`minor`](clbeaconregion/minor.md) values to distinguish among different beacons in your installation.

If you want to configure the current iOS device as a Bluetooth beacon, create a beacon region with the appropriate identifying information. You can then call the [`peripheralData(withMeasuredPower:)`](clbeaconregion/peripheraldata(withmeasuredpower_)~9080ca.md) method of the region to get a dictionary that you can use to advertise the device with the Core Bluetooth framework. For more information about using that framework to advertise the device as a beacon, see [Turning an iOS device into an iBeacon device](turning-an-ios-device-into-an-ibeacon-device.md).

For information about how to detect beacons, see [Determining the proximity to an iBeacon device](determining-the-proximity-to-an-ibeacon-device.md).

## Topics

### Creating a beacon region

- [`init(beaconIdentityConstraint:identifier:)`](clbeaconregion/init(beaconidentityconstraint_identifier_)~6c9516.md) — Creates and returns a region object that targets beacons that satisfy the specified beacon identity constraints. *(deprecated)*
- [`init(uuid:identifier:)`](clbeaconregion/init(uuid_identifier_)-6hg8v~e305a7.md) — Creates and returns a region object that targets beacons with the specified UUID. *(deprecated)*
- [`init(uuid:major:identifier:)`](clbeaconregion/init(uuid_major_identifier_)-8ur0j~326fdb.md) — Creates and returns a region object that targets beacons with the specified UUID and major value. *(deprecated)*
- [`init(uuid:major:minor:identifier:)`](clbeaconregion/init(uuid_major_minor_identifier_)-24h7w~32e6b3.md) — Creates and returns a region object that targets beacons with the specified UUID, and major and minor values. *(deprecated)*
- [`CLBeaconMajorValue`](clbeaconmajorvalue.md) — The most significant value in a beacon.
- [`CLBeaconMinorValue`](clbeaconminorvalue.md) — The least significant value in a beacon.

### Getting the beacon identity

- [`uuid`](clbeaconregion/uuid.md) — The UUID value from the beacon identity constraint that defines the beacon region. *(deprecated)*
- [`major`](clbeaconregion/major.md) — The major value from the beacon identity constraint that defines the beacon region. *(deprecated)*
- [`minor`](clbeaconregion/minor.md) — The minor value from the beacon identity constraint that defines the beacon region. *(deprecated)*
- [`beaconIdentityConstraint`](clbeaconregion/beaconidentityconstraint.md) — The beacon identity constraint that defines the beacon region. *(deprecated)*

### Specifying when to send notifications

- [`notifyEntryStateOnDisplay`](clbeaconregion/notifyentrystateondisplay.md) — A Boolean value that indicates whether Core Location sends beacon notifications when the device’s display is on. *(deprecated)*

### Getting the beacon’s advertisement data

- [`peripheralData(withMeasuredPower:)`](clbeaconregion/peripheraldata(withmeasuredpower_)~9080ca.md) — Retrieves data that you can use to advertise the current device as a beacon. *(deprecated)*

### Deprecated

- [`init(proximityUUID:identifier:)`](clbeaconregion/init(proximityuuid_identifier_)~acc61e.md) — Creates and returns a region object that targets a beacon with the specified UUID. *(deprecated)*
- [`init(proximityUUID:major:identifier:)`](clbeaconregion/init(proximityuuid_major_identifier_)~5d441f.md) — Creates and returns a region object that targets a beacon with the specified proximity ID and major value. *(deprecated)*
- [`init(proximityUUID:major:minor:identifier:)`](clbeaconregion/init(proximityuuid_major_minor_identifier_)~e8ce87.md) — Creates and returns a region object that targets a beacon with the specified proximity ID, major value, and minor value. *(deprecated)*
- [`proximityUUID`](clbeaconregion/proximityuuid.md) — The unique ID of the beacons you’re targeting. *(deprecated)*

### Initializers

- [`init(UUID:identifier:)`](clbeaconregion/init(uuid_identifier_)-6114g~19fab2.md) *(deprecated)*
- [`init(UUID:major:identifier:)`](clbeaconregion/init(uuid_major_identifier_)-71t0b~faf731.md) *(deprecated)*
- [`init(UUID:major:minor:identifier:)`](clbeaconregion/init(uuid_major_minor_identifier_)-9ejej~461498.md) *(deprecated)*

## Relationships

### Inherits From

- [`CLRegion`](clregion.md) — A base class representing an area that can be monitored.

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

### Classes

- [`CLBeaconIdentityConstraint`](clbeaconidentityconstraint.md) — Identity characteristics that can match one or more beacons. *(deprecated)*
- [`CLCircularRegion`](clcircularregion.md) — A circular geographic region that a center point and radius deine. *(deprecated)*
