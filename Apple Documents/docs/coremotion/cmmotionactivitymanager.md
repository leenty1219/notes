---
title: "CMMotionActivityManager"
path: /documentation/coremotion/cmmotionactivitymanager
url: https://developer.apple.com/documentation/coremotion/cmmotionactivitymanager
kind: class
module: Core Motion
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, watchOS 2.0+"
---

# CMMotionActivityManager

*Class*

An object that manages access to the motion data stored by the device.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, watchOS 2.0+

```swift
class CMMotionActivityManager
```

## Overview

Motion data reflects whether the user is walking, running, in a vehicle, or stationary for periods of time. Using this class, you can ask for notifications when the current type of motion changes or you can gather past motion change data. For example, a navigation app might look for changes in the current type of motion and offer different directions for each.

> **Important**
>
>  To use this API, you must include the [`NSMotionUsageDescription`](../bundleresources/information-property-list/nsmotionusagedescription.md) key in your app’s `Info.plist` file and provide a usage description string for this key. The usage description appears in the prompt that the user must accept the first time the system asks the user to access motion data for your app. If you don’t include a usage description string, your app crashes when you call this API.

## Topics

### Determining Activity Availability

- [`isActivityAvailable()`](cmmotionactivitymanager/isactivityavailable().md) — Returns a Boolean indicating whether motion data is available on the current device.
- [`authorizationStatus()`](cmmotionactivitymanager/authorizationstatus().md) — Returns a value indicating whether the app is authorized to retrieve stored motion data.
- [`CMAuthorizationStatus`](cmauthorizationstatus.md) — The authorization status for motion-related features.

### Starting and Stopping Activity Updates

- [`startActivityUpdates(to:withHandler:)`](cmmotionactivitymanager/startactivityupdates(to_withhandler_)~5bc43b.md) — Starts the delivery of current motion data updates to your app.
- [`stopActivityUpdates()`](cmmotionactivitymanager/stopactivityupdates().md) — Stops the delivery of motion updates to your app
- [`CMMotionActivityHandler`](cmmotionactivityhandler.md) — A block that reports the current motion associated with the device.

### Getting Historical Activity Data

- [`queryActivityStarting(from:to:to:withHandler:)`](cmmotionactivitymanager/queryactivitystarting(from_to_to_withhandler_)~db03dd.md) — Gathers and returns historical motion data for the specified time period
- [`CMMotionActivityQueryHandler`](cmmotionactivityqueryhandler.md) — A block that reports the motion updates that occurred between the specified query interval.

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

### Activity

- [`CMHeadphoneActivityManager`](cmheadphoneactivitymanager.md) — An object that starts and manages headphone activity services.
- [`CMMotionActivity`](cmmotionactivity.md) — The data for a single motion update event.
- [Getting motion-activity data from headphones](getting-motion-activity-data-from-headphones.md) — Configure your app to listen for motion-activity changes from headphones.
