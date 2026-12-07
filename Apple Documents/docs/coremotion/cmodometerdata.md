---
title: "CMOdometerData"
path: /documentation/coremotion/cmodometerdata
url: https://developer.apple.com/documentation/coremotion/cmodometerdata
kind: class
module: Core Motion
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+, watchOS 1.0+"
---

# CMOdometerData

*Class*

A class that represents odometer data for workouts.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+, watchOS 1.0+

```swift
class CMOdometerData
```

## Overview

To get the measurements, use the [`speed`](cmodometerdata/speed.md) and [`slope`](cmodometerdata/slope-96hlt.md) properties. To compute distances, use the [`deltaDistance`](cmodometerdata/deltadistance.md) and [`deltaAltitude`](cmodometerdata/deltaaltitude.md) properties.

## Topics

### Getting speed and slope

- [`speed`](cmodometerdata/speed.md) — The instantaneous velocity of the device, measured in meters per second.
- [`slope`](cmodometerdata/slope-9h3m4.md) — The slope at the location toward the direction of travel, measured in degrees.
- [`maxAbsSlope`](cmodometerdata/maxabsslope-9mnfd.md) — The maximum absolute slope at the location toward all directions, measured in degrees.

### Getting date and times

- [`startDate`](cmodometerdata/startdate.md) — The time that the device starts recording the odometer data.
- [`endDate`](cmodometerdata/enddate.md) — The time that the device stops recording the odometer data.
- [`gpsDate`](cmodometerdata/gpsdate.md) — The time of the GPS measurement associated with the location.

### Measuring distances

- [`deltaDistance`](cmodometerdata/deltadistance.md) — The change in distance that the user travels since the last location, measured in meters.
- [`deltaAltitude`](cmodometerdata/deltaaltitude.md) — The change in altitude above mean sea level associated with the location, measured in meters.

### Getting the location accuracy

- [`speedAccuracy`](cmodometerdata/speedaccuracy.md) — The accuracy of the speed value.
- [`verticalAccuracy`](cmodometerdata/verticalaccuracy.md) — The validity of the altitude values and their estimated uncertainty, measured in meters.
- [`deltaDistanceAccuracy`](cmodometerdata/deltadistanceaccuracy.md) — The accuracy of the change in distance value.

### Getting the device

- [`originDevice`](cmodometerdata/origindevice.md) — The device that measures the data.
- [`CMOdometerOriginDevice`](cmodometerorigindevice.md) — The device that the odometer sample originates from.

### Initializers

- [`init(coder:)`](cmodometerdata/init(coder_)~4dd5ba.md)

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
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Pedometer and fitness

- [`CMPedometer`](cmpedometer.md) — An object for fetching the system-generated live walking data.
- [`CMPedometerData`](cmpedometerdata.md) — Information about the distance traveled by a user on foot.
- [`CMPedometerEvent`](cmpedometerevent.md) — A change in the user’s pedestrian activity.
- [`CMStepCounter`](cmstepcounter.md) — The number of steps the user has taken with the device. *(deprecated)*
- [`CMHighFrequencyHeartRateData`](cmhighfrequencyheartratedata.md) — A class that represents heart rate data collected at 1 Hz.
