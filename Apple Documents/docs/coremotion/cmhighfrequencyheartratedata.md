---
title: "CMHighFrequencyHeartRateData"
path: /documentation/coremotion/cmhighfrequencyheartratedata
url: https://developer.apple.com/documentation/coremotion/cmhighfrequencyheartratedata
kind: class
module: Core Motion
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, watchOS 10.0+"
---

# CMHighFrequencyHeartRateData

*Class*

A class that represents heart rate data collected at 1 Hz.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, watchOS 10.0+

```swift
class CMHighFrequencyHeartRateData
```

## Overview

Use the [`heartRate`](cmhighfrequencyheartratedata/heartrate.md) property to get the data, and the [`confidence`](cmhighfrequencyheartratedata/confidence.md) property for the accuracy.

## Topics

### Accessing heart rate data

- [`heartRate`](cmhighfrequencyheartratedata/heartrate.md) — The heart rate value in units of beats per minute (BPM).
- [`confidence`](cmhighfrequencyheartratedata/confidence.md) — The confidence level of the heart rate value.
- [`CMHighFrequencyHeartRateDataConfidence`](cmhighfrequencyheartratedataconfidence.md) — The level of confidence in the accuracy of the heart rate data.

### Getting the sample date

- [`date`](cmhighfrequencyheartratedata/date.md) — The time the heart rate value occurs.

## Relationships

### Inherits From

- [`CMLogItem`](cmlogitem.md) — The base class for all motion-related data objects.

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
- [`CMPedometerData`](cmpedometerdata.md) — Information about the distance traveled by a user on foot.
- [`CMPedometerEvent`](cmpedometerevent.md) — A change in the user’s pedestrian activity.
- [`CMStepCounter`](cmstepcounter.md) — The number of steps the user has taken with the device. *(deprecated)*
- [`CMOdometerData`](cmodometerdata.md) — A class that represents odometer data for workouts.
