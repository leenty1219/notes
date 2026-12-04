---
title: "earliestBeginDate"
path: /documentation/backgroundtasks/bgtaskrequest/earliestbegindate
url: https://developer.apple.com/documentation/backgroundtasks/bgtaskrequest/earliestbegindate
kind: property
module: Background Tasks
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, tvOS 13.0+, visionOS 1.0+"
---

# earliestBeginDate

*Instance Property*

The earliest date and time at which to run the task.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, tvOS 13.0+, visionOS 1.0+

```swift
var earliestBeginDate: Date? { get set }
```

## Discussion

Specify `nil` for no start delay.

Setting the property indicates that the background task shouldn’t start any earlier than this date. However, the system doesn’t guarantee launching the task at the specified date, but only that it won’t begin sooner.

## See Also

### Configuring a Task Request

- [`identifier`](identifier.md) — The identifier of the task associated with the request.
