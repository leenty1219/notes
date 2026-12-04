---
title: "CLCircularRegion"
path: /documentation/corelocation/clcircularregion
url: https://developer.apple.com/documentation/corelocation/clcircularregion
kind: class
module: Core Location
platforms: "iOS 7.0+ (deprecated 27.2), iPadOS 7.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.10+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.0), watchOS 2.0+ (deprecated 27.2)"
---

# CLCircularRegion

*Class*

A circular geographic region that a center point and radius deine.

**Availability:** iOS 7.0+ (deprecated 27.2), iPadOS 7.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.10+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.0), watchOS 2.0+ (deprecated 27.2)

```swift
class CLCircularRegion
```

## Overview

The [`CLCircularRegion`](clcircularregion.md) class defines the location and boundaries for a circular geographic region. You can use instances of this class to define geofences for a specific location. The crossing of a geofence’s boundary causes the location manager to notify its delegate.

## Topics

### Creating a circular region

- [`init(center:radius:identifier:)`](clcircularregion/init(center_radius_identifier_)~0b0108.md) — Creates and returns a region object defining a circular geographic area. *(deprecated)*

### Getting the circle’s center and radius

- [`center`](clcircularregion/center.md) — The center point of the geographic area. *(deprecated)*
- [`radius`](clcircularregion/radius.md) — The radius (measured in meters) that defines the geographic area’s outer boundary. *(deprecated)*

### Performing hit testing in the region

- [`contains(_:)`](clcircularregion/contains(__)~6f3567.md) — Returns a Boolean value indicating whether the geographic area contains the specified coordinate. *(deprecated)*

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

- [`CLBeaconRegion`](clbeaconregion.md) — A region for detecting the presence of iBeacon devices. *(deprecated)*
- [`CLBeaconIdentityConstraint`](clbeaconidentityconstraint.md) — Identity characteristics that can match one or more beacons. *(deprecated)*
