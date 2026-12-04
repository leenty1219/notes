---
title: "CLLocationSourceInformation"
path: /documentation/corelocation/cllocationsourceinformation
url: https://developer.apple.com/documentation/corelocation/cllocationsourceinformation
kind: class
module: Core Location
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# CLLocationSourceInformation

*Class*

Information about the source that provides a location.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
class CLLocationSourceInformation
```

## Overview

[`CLLocationSourceInformation`](cllocationsourceinformation.md) contains information about the source that provides a [`CLLocation`](cllocation.md) instance, such as instances that [`locationManager(_:didUpdateLocations:)`](cllocationmanagerdelegate/locationmanager(__didupdatelocations_)~49f315.md) delivers. For example, an app may choose to check the source information and reject locations if the [`isSimulatedBySoftware`](cllocationsourceinformation/issimulatedbysoftware.md) property is `true` when the developer isn’t debugging or testing the app.

## Topics

### Creating a location source information object

- [`init(softwareSimulationState:andExternalAccessoryState:)`](cllocationsourceinformation/init(softwaresimulationstate_andexternalaccessorystate_)~2acf2b.md) — Creates an instance of location source information.

### Identifying the source of location data

- [`isProducedByAccessory`](cllocationsourceinformation/isproducedbyaccessory.md) — A Boolean value that indicates whether the system receives the location from an external accessory.
- [`isSimulatedBySoftware`](cllocationsourceinformation/issimulatedbysoftware.md) — A Boolean value that indicates whether the system generates the location using on-device software simulation.

### Initializers

- [`init(coder:)`](cllocationsourceinformation/init(coder_)~4dd5ba.md)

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
- [`CLVisit`](clvisit.md) — Information about the user’s location during a specific period of time.
- [Monitoring location changes with Core Location](monitoring-location-changes-with-core-location.md) — Define boundaries and act on user location updates.
- [`CLServiceSession`](clservicesession-pt7n.md) — An object that provides diagnostics about an app’s authorization to use location services.
