---
title: "CLVisit"
path: /documentation/corelocation/clvisit
url: https://developer.apple.com/documentation/corelocation/clvisit
kind: class
module: Core Location
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.15+"
---

# CLVisit

*Class*

Information about the user’s location during a specific period of time.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.15+

```swift
class CLVisit
```

## Overview

A [`CLVisit`](clvisit.md) object encapsulates information about places that the user has been. Visit objects are created by the system and delivered by the [`CLLocationManager`](cllocationmanager.md) object to its delegate after you start the delivery of events. The visit includes the location where the visit occurred and information about the arrival and departure times as relevant. You do not create visit objects directly, nor should you subclass [`CLVisit`](clvisit.md).

Visit objects contain as much information about the visit as possible but may not always include both the arrival and departure times. For example, when the user arrives at a location, the system may send an event with only an arrival time. When the user departs a location, the event can contain both the arrival time (if your app was monitoring visits prior to the user’s arrival) and the departure time.

## Topics

### Getting the location

- [`coordinate`](clvisit/coordinate.md) — The geographical coordinate information.
- [`horizontalAccuracy`](clvisit/horizontalaccuracy.md) — The horizontal accuracy (in meters) of the specified coordinate.

### Getting the visit duration

- [`arrivalDate`](clvisit/arrivaldate.md) — The approximate time at which the user arrived at the specified location.
- [`departureDate`](clvisit/departuredate.md) — The approximate time at which the user left the specified location.

### Initializers

- [`init(coder:)`](clvisit/init(coder_)~4dd5ba.md)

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

### Location updates

- [Getting the current location of a device](getting-the-current-location-of-a-device.md) — Start location services and provide information the system needs to optimize power usage for those services.
- [Handling location updates in the background](handling-location-updates-in-the-background.md) — Configure your app to receive location updates when it isn’t running in the foreground.
- [Creating a location push service extension](creating-a-location-push-service-extension.md) — Add and configure an extension to enable your location-sharing app to access a person’s location in response to a request from someone else.
- [`CLLocation`](cllocation.md) — The latitude, longitude, and course information reported by the system.
- [`CLLocationCoordinate2D`](cllocationcoordinate2d.md) — The latitude and longitude associated with a location, specified using the WGS 84 reference frame.
- [`CLFloor`](clfloor.md) — The floor of a building on which the user’s device is located.
- [`CLLocationSourceInformation`](cllocationsourceinformation.md) — Information about the source that provides a location.
- [Monitoring location changes with Core Location](monitoring-location-changes-with-core-location.md) — Define boundaries and act on user location updates.
- [`CLServiceSession`](clservicesession-pt7n.md) — An object that provides diagnostics about an app’s authorization to use location services.
