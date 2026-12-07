---
title: "CMPedometerEvent"
path: /documentation/coremotion/cmpedometerevent
url: https://developer.apple.com/documentation/coremotion/cmpedometerevent
kind: class
module: Core Motion
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+, watchOS 3.0+"
---

# CMPedometerEvent

*Class*

A change in the user’s pedestrian activity.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+, watchOS 3.0+

```swift
class CMPedometerEvent
```

## Topics

### Pedometer Data

- [`date`](cmpedometerevent/date.md) — The date on which the pedometer event was recorded.
- [`type`](cmpedometerevent/type.md) — The type of change that occurred.
- [`CMPedometerEventType`](cmpedometereventtype.md) — Constants indicating the change that occurred to the user’s pedestrian activity.

### Initializers

- [`init(coder:)`](cmpedometerevent/init(coder_)~4dd5ba.md)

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
- [`CMPedometerData`](cmpedometerdata.md) — Information about the distance traveled by a user on foot.
- [`CMStepCounter`](cmstepcounter.md) — The number of steps the user has taken with the device. *(deprecated)*
- [`CMOdometerData`](cmodometerdata.md) — A class that represents odometer data for workouts.
- [`CMHighFrequencyHeartRateData`](cmhighfrequencyheartratedata.md) — A class that represents heart rate data collected at 1 Hz.
