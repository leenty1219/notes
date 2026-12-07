---
title: "stopStepCountingUpdates()"
path: /documentation/coremotion/cmstepcounter/stopstepcountingupdates()
url: https://developer.apple.com/documentation/coremotion/cmstepcounter/stopstepcountingupdates()
kind: method
module: Core Motion
platforms: "iOS 7.0+ (deprecated 8.0), iPadOS 7.0+ (deprecated 8.0), Mac Catalyst 13.1+ (deprecated 13.1), visionOS 1.0+ (deprecated 1.0)"
---

# stopStepCountingUpdates()

*Instance Method*

Stops the delivery of step-counting updates to your app.

**Availability:** iOS 7.0+ (deprecated 8.0), iPadOS 7.0+ (deprecated 8.0), Mac Catalyst 13.1+ (deprecated 13.1), visionOS 1.0+ (deprecated 1.0)

```swift
func stopStepCountingUpdates()
```

## Discussion

Call this method to stop the delivery of updates that you started by calling the [`startStepCountingUpdates(to:updateOn:withHandler:)`](startstepcountingupdates(to_updateon_withhandler_)~0e5b2f.md) method. This method does not stop queries started using the [`queryStepCountStarting(from:to:to:withHandler:)`](querystepcountstarting(from_to_to_withhandler_)~9e7231.md) method.

## See Also

### Starting and Stopping Step Counting Updates

- [`startStepCountingUpdates(to:updateOn:withHandler:)`](startstepcountingupdates(to_updateon_withhandler_)~0e5b2f.md) — Starts the delivery of current step-counting data to your app. *(deprecated)*
- [`CMStepUpdateHandler`](../cmstepupdatehandler.md) — A block that reports the number of steps recorded since updates began.
