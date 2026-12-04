---
title: "CMPedometerData"
path: /documentation/coremotion/cmpedometerdata
url: https://developer.apple.com/documentation/coremotion/cmpedometerdata
kind: class
module: Core Motion
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.15+, watchOS 2.0+"
---

# CMPedometerData

*Class*

Information about the distance traveled by a user on foot.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.15+, watchOS 2.0+

```swift
class CMPedometerData
```

## Overview

You do not create instances of this class yourself. Instead, you use a [`CMPedometer`](cmpedometer.md) object to request pedometer data from the system. The data for each request is packaged into an instance of this class and delivered to the handlers you registered with the pedometer object.

## Topics

### Getting the Dates

- [`startDate`](cmpedometerdata/startdate.md) — The start time for the pedometer data.
- [`endDate`](cmpedometerdata/enddate.md) — The end time for the pedometer data.

### Getting the Pedestrian Data

- [`numberOfSteps`](cmpedometerdata/numberofsteps.md) — The number of steps taken by the user.
- [`distance`](cmpedometerdata/distance.md) — The estimated distance (in meters) traveled by the user.
- [`averageActivePace`](cmpedometerdata/averageactivepace.md) — The average pace of the user, measured in seconds per meter.
- [`currentPace`](cmpedometerdata/currentpace.md) — The current pace of the user, measured in seconds per meter.
- [`currentCadence`](cmpedometerdata/currentcadence.md) — The rate at which steps are taken, measured in steps per second.

### Getting the Floor Counts

- [`floorsAscended`](cmpedometerdata/floorsascended.md) — The approximate number of floors ascended by walking.
- [`floorsDescended`](cmpedometerdata/floorsdescended.md) — The approximate number of floors descended by walking.

### Initializers

- [`init(coder:)`](cmpedometerdata/init(coder_)~4dd5ba.md)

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

### Pedometer and fitness

- [`CMPedometer`](cmpedometer.md) — An object for fetching the system-generated live walking data.
- [`CMPedometerEvent`](cmpedometerevent.md) — A change in the user’s pedestrian activity.
- [`CMStepCounter`](cmstepcounter.md) — The number of steps the user has taken with the device. *(deprecated)*
- [`CMOdometerData`](cmodometerdata.md) — A class that represents odometer data for workouts.
- [`CMHighFrequencyHeartRateData`](cmhighfrequencyheartratedata.md) — A class that represents heart rate data collected at 1 Hz.
