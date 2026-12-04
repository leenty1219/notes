---
title: "CMStepUpdateHandler"
path: /documentation/coremotion/cmstepupdatehandler
url: https://developer.apple.com/documentation/coremotion/cmstepupdatehandler
kind: typealias
module: Core Motion
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.15+, visionOS 1.0+"
---

# CMStepUpdateHandler

*Type Alias*

A block that reports the number of steps recorded since updates began.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.15+, visionOS 1.0+

```swift
typealias CMStepUpdateHandler = (Int, Date, (any Error)?) -> Void
```

## Discussion

This block takes the following parameters:

- **`numberOfSteps`**: The total number of steps since the [`startStepCountingUpdates(to:updateOn:withHandler:)`](cmstepcounter/startstepcountingupdates(to_updateon_withhandler_)~0e5b2f.md) method was called.
- **`timestamp`**: The time at which the current step count was reported.
- **`error`**: An error object indicating that there was a problem gathering the data or `nil` if the number of steps was determined correctly.

## See Also

### Starting and Stopping Step Counting Updates

- [`startStepCountingUpdates(to:updateOn:withHandler:)`](cmstepcounter/startstepcountingupdates(to_updateon_withhandler_)~0e5b2f.md) — Starts the delivery of current step-counting data to your app. *(deprecated)*
- [`stopStepCountingUpdates()`](cmstepcounter/stopstepcountingupdates().md) — Stops the delivery of step-counting updates to your app. *(deprecated)*
