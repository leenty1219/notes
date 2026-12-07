---
title: "CMPedometer"
path: /documentation/coremotion/cmpedometer
url: https://developer.apple.com/documentation/coremotion/cmpedometer
kind: class
module: Core Motion
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.15+, watchOS 2.0+"
---

# CMPedometer

*Class*

An object for fetching the system-generated live walking data.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.15+, watchOS 2.0+

```swift
class CMPedometer
```

## Overview

You use a pedometer object to retrieve step counts and other information about the distance traveled and the number of floors ascended or descended. The pedometer object manages a cache of historic data that you can query or you can ask for live updates as the data is processed.

To use a pedometer object, create an instance of this class and call the appropriate methods. Use the [`queryPedometerData(from:to:withHandler:)`](cmpedometer/querypedometerdata(from_to_withhandler_)~d9953a.md) method to retrieve data that has already been gathered. To get live updates, use the [`startUpdates(from:withHandler:)`](cmpedometer/startupdates(from_withhandler_)~021099.md) method to start the delivery of events to the handler you provide.

> **Important**
>
>  To use this API, you must include the [`NSMotionUsageDescription`](../bundleresources/information-property-list/nsmotionusagedescription.md) key in your app’s `Info.plist` file and provide a usage description string for this key. The usage description appears in the prompt that the user must accept the first time the system asks the user to access motion data for your app. If you don’t include a usage description string, your app crashes when you call this API.

## Topics

### Determining Pedometer Availability

- [`isStepCountingAvailable()`](cmpedometer/isstepcountingavailable().md) — Returns a Boolean value indicating whether step counting is available on the current device.
- [`isDistanceAvailable()`](cmpedometer/isdistanceavailable().md) — Returns a Boolean value indicating whether distance estimation is available on the current device.
- [`isFloorCountingAvailable()`](cmpedometer/isfloorcountingavailable().md) — Returns a Boolean value indicating whether floor counting is available on the current device.
- [`isPaceAvailable()`](cmpedometer/ispaceavailable().md) — Returns a Boolean value indicating whether pace information is available on the current device.
- [`isCadenceAvailable()`](cmpedometer/iscadenceavailable().md) — Returns a Boolean value indicating whether cadence information is available on the current device.
- [`isPedometerEventTrackingAvailable()`](cmpedometer/ispedometereventtrackingavailable().md) — Returns a Boolean value indicating whether pedometer events are available on the current device.
- [`authorizationStatus()`](cmpedometer/authorizationstatus().md) — Returns a value indicating whether the app is authorized to gather pedometer data.
- [`CMAuthorizationStatus`](cmauthorizationstatus.md) — The authorization status for motion-related features.

### Gathering Live Pedometer Data

- [`startUpdates(from:withHandler:)`](cmpedometer/startupdates(from_withhandler_)~021099.md) — Starts the delivery of recent pedestrian-related data to your app.
- [`stopUpdates()`](cmpedometer/stopupdates().md) — Stops the delivery of recent pedestrian data updates to your app.
- [`startEventUpdates(handler:)`](cmpedometer/starteventupdates(handler_)~7a20f4.md) — Starts the delivery of pedometer events to your app.
- [`stopEventUpdates()`](cmpedometer/stopeventupdates().md) — Stops the delivery of pedometer events to your app.
- [`CMPedometerHandler`](cmpedometerhandler.md) — A block for processing pedometer-related data.
- [`CMPedometerEventHandler`](cmpedometereventhandler.md) — A block for processing pedometer events.

### Fetching Historical Pedometer Data

- [`queryPedometerData(from:to:withHandler:)`](cmpedometer/querypedometerdata(from_to_withhandler_)~d9953a.md) — Retrieves the data between the specified start and end dates.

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

- [`CMPedometerData`](cmpedometerdata.md) — Information about the distance traveled by a user on foot.
- [`CMPedometerEvent`](cmpedometerevent.md) — A change in the user’s pedestrian activity.
- [`CMStepCounter`](cmstepcounter.md) — The number of steps the user has taken with the device. *(deprecated)*
- [`CMOdometerData`](cmodometerdata.md) — A class that represents odometer data for workouts.
- [`CMHighFrequencyHeartRateData`](cmhighfrequencyheartratedata.md) — A class that represents heart rate data collected at 1 Hz.
