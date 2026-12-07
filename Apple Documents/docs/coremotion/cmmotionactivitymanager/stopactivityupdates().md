---
title: "stopActivityUpdates()"
path: /documentation/coremotion/cmmotionactivitymanager/stopactivityupdates()
url: https://developer.apple.com/documentation/coremotion/cmmotionactivitymanager/stopactivityupdates()
kind: method
module: Core Motion
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, watchOS 2.0+"
---

# stopActivityUpdates()

*Instance Method*

Stops the delivery of motion updates to your app

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, watchOS 2.0+

```swift
func stopActivityUpdates()
```

## Discussion

Call this method to stop the delivery of updates that you started by calling the [`startActivityUpdates(to:withHandler:)`](startactivityupdates(to_withhandler_)~5bc43b.md) method. This method does not stop queries started using the [`queryActivityStarting(from:to:to:withHandler:)`](queryactivitystarting(from_to_to_withhandler_)~db03dd.md) method.

## See Also

### Starting and Stopping Activity Updates

- [`startActivityUpdates(to:withHandler:)`](startactivityupdates(to_withhandler_)~5bc43b.md) — Starts the delivery of current motion data updates to your app.
- [`CMMotionActivityHandler`](../cmmotionactivityhandler.md) — A block that reports the current motion associated with the device.
