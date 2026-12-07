---
title: "CLLocation"
path: /documentation/corelocation/cllocation
url: https://developer.apple.com/documentation/corelocation/cllocation
kind: class
module: Core Location
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CLLocation

*Class*

The latitude, longitude, and course information reported by the system.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class CLLocation
```

## Mentioned in

- [Converting between coordinates and user-friendly place names](converting-between-coordinates-and-user-friendly-place-names.md)
- [Getting heading and course information](getting-heading-and-course-information.md)

## Overview

A [`CLLocation`](cllocation.md) object contains the geographical location and altitude of a device, along with values indicating the accuracy of those measurements and when they were collected. In iOS, a location object also contains course information — that is, the speed and heading in which the device was moving.

Typically, you don’t create location objects yourself. After you request location updates from your [`CLLocationManager`](cllocationmanager.md) object, the system uses onboard sensors to gather location data and report that data to your app. Some services also return previously collected location data, which you can use as context to improve your services. You can always retrieve the most recently collected location from the [`location`](cllocationmanager/location.md) property of your [`CLLocationManager`](cllocationmanager.md) object. You may create location objects yourself when you want to cache custom location data or calculate the distance between two geographical coordinates.

Use [`CLLocation`](cllocation.md) objects as-is, and don’t subclass them.

## Topics

### Creating a location object

- [`init(latitude:longitude:)`](cllocation/init(latitude_longitude_)~c89867.md) — Creates a location object with the specified latitude and longitude.
- [`init(coordinate:altitude:horizontalAccuracy:verticalAccuracy:timestamp:)`](cllocation/init(coordinate_altitude_horizontalaccuracy_verticalaccuracy_timestamp_)~29ba75.md) — Creates a location object with the specified coordinate and altitude information.
- [`init(coordinate:altitude:horizontalAccuracy:verticalAccuracy:course:speed:timestamp:)`](cllocation/init(coordinate_altitude_horizontalaccuracy_verticalaccuracy_course_speed_timestamp_)~90dcb0.md) — Creates a location object with the specified coordinate, altitude, and course information.
- [`init(coordinate:altitude:horizontalAccuracy:verticalAccuracy:course:courseAccuracy:speed:speedAccuracy:timestamp:)`](cllocation/init(coordinate_altitude_horizontalaccuracy_verticalaccuracy_course_courseaccuracy_speed_speedaccuracy_timestamp_)~ab139d.md) — Creates a location object with the specified coordinate, altitude, course, and accuracy information.
- [`init(coordinate:altitude:horizontalAccuracy:verticalAccuracy:course:courseAccuracy:speed:speedAccuracy:timestamp:sourceInfo:)`](cllocation/init(coordinate_altitude_horizontalaccuracy_verticalaccuracy_course_courseaccuracy_speed_speedaccuracy_timestamp_sourcei~05fe49.md)

### Getting the location attributes

- [`coordinate`](cllocation/coordinate.md) — The geographical coordinate information.
- [`altitude`](cllocation/altitude.md) — The altitude above mean sea level associated with a location, measured in meters.
- [`ellipsoidalAltitude`](cllocation/ellipsoidalaltitude.md) — The altitude as a height above the World Geodetic System 1984 (WGS84) ellipsoid, measured in meters.
- [`CLLocationDistance`](cllocationdistance.md) — A distance in meters from an existing location.
- [`floor`](cllocation/floor.md) — The logical floor of the building in which the user is located.
- [`timestamp`](cllocation/timestamp.md) — The time at which this location was determined.
- [`sourceInformation`](cllocation/sourceinformation.md) — Information about the source that provides the location.

### Getting the location accuracy

- [`horizontalAccuracy`](cllocation/horizontalaccuracy.md) — The radius of uncertainty for the location, measured in meters.
- [`verticalAccuracy`](cllocation/verticalaccuracy.md) — The validity of the altitude values, and their estimated uncertainty, measured in meters.
- [`CLLocationAccuracy`](cllocationaccuracy.md) — The accuracy of a geographical coordinate.

### Measuring the distance between coordinates

- [`distance(from:)`](cllocation/distance(from_)~ccc13e.md) — Returns the distance (measured in meters) from the current object’s location to the specified location.
- [`getDistanceFrom(_:)`](cllocation/getdistancefrom(__)~49a74e.md) — Returns the distance (measured in meters) from the current object’s location to the specified location. *(deprecated)*

### Getting speed and course information

- [`speed`](cllocation/speed.md) — The instantaneous speed of the device, measured in meters per second.
- [`speedAccuracy`](cllocation/speedaccuracy.md) — The accuracy of the speed value, measured in meters per second.
- [`course`](cllocation/course.md) — The direction in which the device is traveling, measured in degrees and relative to due north.
- [`courseAccuracy`](cllocation/courseaccuracy.md) — The accuracy of the course value, measured in degrees.
- [`CLLocationSpeed`](cllocationspeed.md) — The velocity (measured in meters per second) at which the device is moving.
- [`CLLocationDirection`](cllocationdirection.md) — An azimuth that is measured in degrees relative to true north.
- [`CLLocationSpeedAccuracy`](cllocationspeedaccuracy.md) — The accuracy of a speed.
- [`CLLocationDirectionAccuracy`](cllocationdirectionaccuracy.md) — The accuracy of a compass heading.

### Initializers

- [`init(coder:)`](cllocation/init(coder_)~4dd5ba.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CKRecordValue`](../cloudkit/ckrecordvalue-c.protocol.md) — The protocol that provides strong type-checking for objects that the CloudKit framework stores on the server.
- [`CKRecordValueProtocol`](../cloudkit/ckrecordvalueprotocol.md) — A description of a CloudKit record value.
- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Location updates

- [Getting the current location of a device](getting-the-current-location-of-a-device.md) — Start location services and provide information the system needs to optimize power usage for those services.
- [Handling location updates in the background](handling-location-updates-in-the-background.md) — Configure your app to receive location updates when it isn’t running in the foreground.
- [Creating a location push service extension](creating-a-location-push-service-extension.md) — Add and configure an extension to enable your location-sharing app to access a person’s location in response to a request from someone else.
- [`CLLocationCoordinate2D`](cllocationcoordinate2d.md) — The latitude and longitude associated with a location, specified using the WGS 84 reference frame.
- [`CLFloor`](clfloor.md) — The floor of a building on which the user’s device is located.
- [`CLVisit`](clvisit.md) — Information about the user’s location during a specific period of time.
- [`CLLocationSourceInformation`](cllocationsourceinformation.md) — Information about the source that provides a location.
- [Monitoring location changes with Core Location](monitoring-location-changes-with-core-location.md) — Define boundaries and act on user location updates.
- [`CLServiceSession`](clservicesession-pt7n.md) — An object that provides diagnostics about an app’s authorization to use location services.
