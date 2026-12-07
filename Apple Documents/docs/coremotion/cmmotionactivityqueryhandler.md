---
title: "CMMotionActivityQueryHandler"
path: /documentation/coremotion/cmmotionactivityqueryhandler
url: https://developer.apple.com/documentation/coremotion/cmmotionactivityqueryhandler
kind: typealias
module: Core Motion
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, watchOS 2.0+"
---

# CMMotionActivityQueryHandler

*Type Alias*

A block that reports the motion updates that occurred between the specified query interval.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, watchOS 2.0+

```swift
typealias CMMotionActivityQueryHandler = ([CMMotionActivity]?, (any Error)?) -> Void
```

## Discussion

This block takes the following parameters:

- **`activities`**: An array of [`CMMotionActivity`](cmmotionactivity.md) objects indicating the updates that occurred. The objects in the array are ordered by the time at which they occurred in the specified time interval. Use the [`startDate`](cmmotionactivity/startdate.md) property in each motion object to determine when the update occurred.
- **`error`**: An error object indicating that there was a problem gathering the data or `nil` if the motion data was determined correctly.

## See Also

### Getting Historical Activity Data

- [`queryActivityStarting(from:to:to:withHandler:)`](cmmotionactivitymanager/queryactivitystarting(from_to_to_withhandler_)~db03dd.md) — Gathers and returns historical motion data for the specified time period
