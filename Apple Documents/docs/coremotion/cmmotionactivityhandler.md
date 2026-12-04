---
title: "CMMotionActivityHandler"
path: /documentation/coremotion/cmmotionactivityhandler
url: https://developer.apple.com/documentation/coremotion/cmmotionactivityhandler
kind: typealias
module: Core Motion
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, watchOS 2.0+"
---

# CMMotionActivityHandler

*Type Alias*

A block that reports the current motion associated with the device.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, watchOS 2.0+

```swift
typealias CMMotionActivityHandler = (CMMotionActivity?) -> Void
```

## Discussion

This block takes the following parameter:

- **`activity`**: The motion activity object that defines the current type of motion for the device.

## See Also

### Starting and Stopping Activity Updates

- [`startActivityUpdates(to:withHandler:)`](cmmotionactivitymanager/startactivityupdates(to_withhandler_)~5bc43b.md) — Starts the delivery of current motion data updates to your app.
- [`stopActivityUpdates()`](cmmotionactivitymanager/stopactivityupdates().md) — Stops the delivery of motion updates to your app
