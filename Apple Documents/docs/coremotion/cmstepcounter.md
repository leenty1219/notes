---
title: "CMStepCounter"
path: /documentation/coremotion/cmstepcounter
url: https://developer.apple.com/documentation/coremotion/cmstepcounter
kind: class
module: Core Motion
platforms: "iOS 7.0+ (deprecated 8.0), iPadOS 7.0+ (deprecated 8.0), Mac Catalyst 13.1+ (deprecated 13.1), visionOS 1.0+ (deprecated 1.0)"
---

# CMStepCounter

*Class*

The number of steps the user has taken with the device.

**Availability:** iOS 7.0+ (deprecated 8.0), iPadOS 7.0+ (deprecated 8.0), Mac Catalyst 13.1+ (deprecated 13.1), visionOS 1.0+ (deprecated 1.0)

```swift
class CMStepCounter
```

## Overview

Step information is gathered on devices with the appropriate built-in hardware and stored so that you can run queries to determine the user’s recent physical activity. You use this class to gather both current step data and any historical data.

## Topics

### Determining Step Counting Availability

- [`isStepCountingAvailable()`](cmstepcounter/isstepcountingavailable().md) — Returns a Boolean indicating whether step-counting support is available on the current device. *(deprecated)*

### Starting and Stopping Step Counting Updates

- [`startStepCountingUpdates(to:updateOn:withHandler:)`](cmstepcounter/startstepcountingupdates(to_updateon_withhandler_)~0e5b2f.md) — Starts the delivery of current step-counting data to your app. *(deprecated)*
- [`stopStepCountingUpdates()`](cmstepcounter/stopstepcountingupdates().md) — Stops the delivery of step-counting updates to your app. *(deprecated)*
- [`CMStepUpdateHandler`](cmstepupdatehandler.md) — A block that reports the number of steps recorded since updates began.

### Getting Historical Step Counting Data

- [`queryStepCountStarting(from:to:to:withHandler:)`](cmstepcounter/querystepcountstarting(from_to_to_withhandler_)~9e7231.md) — Gathers and returns historical step count data for the specified time period. *(deprecated)*
- [`CMStepQueryHandler`](cmstepqueryhandler.md) — A block that reports the number of steps for a query operation.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Pedometer and fitness

- [`CMPedometer`](cmpedometer.md) — An object for fetching the system-generated live walking data.
- [`CMPedometerData`](cmpedometerdata.md) — Information about the distance traveled by a user on foot.
- [`CMPedometerEvent`](cmpedometerevent.md) — A change in the user’s pedestrian activity.
- [`CMOdometerData`](cmodometerdata.md) — A class that represents odometer data for workouts.
- [`CMHighFrequencyHeartRateData`](cmhighfrequencyheartratedata.md) — A class that represents heart rate data collected at 1 Hz.
