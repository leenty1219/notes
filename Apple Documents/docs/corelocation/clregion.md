---
title: "CLRegion"
path: /documentation/corelocation/clregion
url: https://developer.apple.com/documentation/corelocation/clregion
kind: class
module: Core Location
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, watchOS 2.0+"
---

# CLRegion

*Class*

A base class representing an area that can be monitored.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, watchOS 2.0+

```swift
class CLRegion
```

## Overview

This is an abstract base class. Instantiate one of the provided subclasses that define specific types of regions. After you create a region, register it with a [`CLLocationManager`](cllocationmanager.md) object with the [`startMonitoring(for:)`](cllocationmanager/startmonitoring(for_)~e7d7cf.md) method. The location manager generates appropriate events whenever the user crosses the boundaries of the region.

## Topics

### Getting the region identifier

- [`identifier`](clregion/identifier.md) — The identifier for the region object.

### Specifying the notification conditions

- [`notifyOnEntry`](clregion/notifyonentry.md) — A Boolean indicating that notifications are generated upon entry into the region.
- [`notifyOnExit`](clregion/notifyonexit.md) — A Boolean indicating that notifications are generated upon exit from the region.

### Deprecated

- [`init(circularRegionWithCenter:radius:identifier:)`](clregion/init(circularregionwithcenter_radius_identifier_)~118062.md) — Initializes and returns a region object defining a circular area. *(deprecated)*
- [`contains(_:)`](clregion/contains(__)~6f3567.md) — Returns a Boolean value indicating whether the region contains the specified coordinate. *(deprecated)*
- [`center`](clregion/center.md) — The center point of the region. *(deprecated)*
- [`radius`](clregion/radius.md) — The radius (measured in meters) that defines the region’s outer boundary. *(deprecated)*

### Initializers

- [`init(coder:)`](clregion/init(coder_)~4dd5ba.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Inherited By

- [`CLBeaconRegion`](clbeaconregion.md) — A region for detecting the presence of iBeacon devices. *(deprecated)*
- [`CLCircularRegion`](clcircularregion.md) — A circular geographic region that a center point and radius deine. *(deprecated)*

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

### Region monitoring

- [Monitoring the user’s proximity to geographic regions](monitoring-the-user-s-proximity-to-geographic-regions.md) — Use condition monitoring to determine when the user enters or leaves a geographic region.
