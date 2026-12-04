---
title: "CLHeading"
path: /documentation/corelocation/clheading
url: https://developer.apple.com/documentation/corelocation/clheading
kind: class
module: Core Location
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.7+, watchOS 2.0+"
---

# CLHeading

*Class*

The orientation of the user’s device, relative to true or magnetic north.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.7+, watchOS 2.0+

```swift
class CLHeading
```

## Overview

A [`CLHeading`](clheading.md) object contains computed values for the device’s azimuth (orientation) relative to true or magnetic north. It also includes the raw data for the three-dimensional vector used to compute those values. A navigation app might use the information to rotate a map so that it reflects the direction that the user is facing.

Typically, you don’t create instances of this class yourself, nor do you subclass it. Instead, you receive instances of this class through the delegate assigned to the [`CLLocationManager`](cllocationmanager.md) object whose [`startUpdatingHeading()`](cllocationmanager/startupdatingheading().md) method you called.

> **Note**
>
>  If you want heading objects to contain valid data for the [`trueHeading`](clheading/trueheading.md) property, configure your location manager object to deliver location updates. You can start the delivery of these updates by calling the location manager object’s [`startUpdatingLocation()`](cllocationmanager/startupdatinglocation().md) method.

## Topics

### Getting the heading values

- [`magneticHeading`](clheading/magneticheading.md) — The heading (measured in degrees) relative to magnetic north.
- [`trueHeading`](clheading/trueheading.md) — The heading (measured in degrees) relative to true north.
- [`headingAccuracy`](clheading/headingaccuracy.md) — The maximum deviation (measured in degrees) between the reported heading and the true geomagnetic heading.

### Getting the raw heading data

- [`x`](clheading/x.md) — The geomagnetic data (measured in microteslas) for the x-axis.
- [`y`](clheading/y.md) — The geomagnetic data (measured in microteslas) for the y-axis.
- [`z`](clheading/z.md) — The geomagnetic data (measured in microteslas) for the z-axis.
- [`CLHeadingComponentValue`](clheadingcomponentvalue.md) — A type used to report magnetic differences reported by the onboard hardware.

### Getting the event timestamp

- [`timestamp`](clheading/timestamp.md) — The time at which this heading was determined.

### Initializers

- [`init(coder:)`](clheading/init(coder_)~4dd5ba.md)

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

### Compass headings

- [Getting heading and course information](getting-heading-and-course-information.md) — Use a device’s orientation and course information for navigation.
- [`CLBodyIdentifiable`](clbodyidentifiable.md) — A type that identifies a physical body or view for heading calculations.
