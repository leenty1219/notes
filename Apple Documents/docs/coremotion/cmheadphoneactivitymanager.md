---
title: "CMHeadphoneActivityManager"
path: /documentation/coremotion/cmheadphoneactivitymanager
url: https://developer.apple.com/documentation/coremotion/cmheadphoneactivitymanager
kind: class
module: Core Motion
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, watchOS 11.0+"
---

# CMHeadphoneActivityManager

*Class*

An object that starts and manages headphone activity services.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, watchOS 11.0+

```swift
class CMHeadphoneActivityManager
```

## Overview

This class delivers headphone activity updates to your app. Use an instance of the manager to determine if the device supports headphone activity updates, and to start and stop updates. Before using this class, check [`isActivityAvailable`](cmheadphoneactivitymanager/isactivityavailable.md) and [`isStatusAvailable`](cmheadphoneactivitymanager/isstatusavailable.md) to make sure the features are available.

This class provides similar information to [`CMMotionActivityManager`](cmmotionactivitymanager.md), except the activity information comes from headphone motion, rather than from device motion.

> **Important**
>
>  In iOS and macOS, include the [`NSMotionUsageDescription`](../bundleresources/information-property-list/nsmotionusagedescription.md) key in your app’s `Info.plist` file. If this key is absent, trying to start headphone activity updates terminates your app.

## Topics

### Checking Availability

- [`isActivityAvailable`](cmheadphoneactivitymanager/isactivityavailable.md) — A Boolean value that indicates whether the current device supports headphone activity.
- [`isActivityActive`](cmheadphoneactivitymanager/isactivityactive.md) — A Boolean value that indicates whether headphone motion activity is active.
- [`isStatusAvailable`](cmheadphoneactivitymanager/isstatusavailable.md) — A Boolean value that indicates whether the current device supports headphone status.
- [`isStatusActive`](cmheadphoneactivitymanager/isstatusactive.md) — A Boolean value that indicates whether headphone status is active.
- [`authorizationStatus()`](cmheadphoneactivitymanager/authorizationstatus().md) — Returns the authorization status for monitoring headphone activity.

### Starting and Stopping Updates

- [`startActivityUpdates(to:withHandler:)`](cmheadphoneactivitymanager/startactivityupdates(to_withhandler_)~5bc43b.md) — Starts headphone activity updates, providing data to the given handler through the given queue.
- [`stopActivityUpdates()`](cmheadphoneactivitymanager/stopactivityupdates().md) — Stops headphone activity updates.
- [`startStatusUpdates(to:withHandler:)`](cmheadphoneactivitymanager/startstatusupdates(to_withhandler_)~a53e33.md) — Starts headphone status updates, providing data to the given handler through the given queue.
- [`stopStatusUpdates()`](cmheadphoneactivitymanager/stopstatusupdates().md) — Stops headphone status updates.

### Supporting Types

- [`CMHeadphoneActivityManager.Status`](cmheadphoneactivitymanager/status.md) — Headphone connection status updates.
- [`CMHeadphoneActivityManager.ActivityHandler`](cmheadphoneactivitymanager/activityhandler.md) — The type for a handler to be invoked when headphone motion activity data is available.
- [`CMHeadphoneActivityManager.StatusHandler`](cmheadphoneactivitymanager/statushandler.md) — The type for a handler to be invoked with status updates.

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

- [`CMMotionActivityManager`](cmmotionactivitymanager.md) — An object that manages access to the motion data stored by the device.
- [`CMMotionActivity`](cmmotionactivity.md) — The data for a single motion update event.
- [Getting motion-activity data from headphones](getting-motion-activity-data-from-headphones.md) — Configure your app to listen for motion-activity changes from headphones.
