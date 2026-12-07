---
title: "tooManyPendingTaskRequests"
path: /documentation/backgroundtasks/bgtaskscheduler/error/toomanypendingtaskrequests
url: https://developer.apple.com/documentation/backgroundtasks/bgtaskscheduler/error/toomanypendingtaskrequests
kind: property
module: Background Tasks
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, tvOS 13.0+, visionOS 1.0+"
---

# tooManyPendingTaskRequests

*Type Property*

A task scheduling error that indicates there are too many pending tasks of the type requested.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, tvOS 13.0+, visionOS 1.0+

```swift
static var tooManyPendingTaskRequests: BGTaskScheduler.Error.Code { get }
```

## Discussion

Try canceling some existing task requests and then resubmit the request that failed.

## See Also

### Getting the error codes

- [`BGTaskScheduler.Error.Code`](code.md) — An enumeration of the task scheduling errors.
- [`notPermitted`](notpermitted.md) — A task scheduling error that indicates the app isn’t permitted to launch the task.
- [`unavailable`](unavailable.md) — A task scheduling error that indicates the app or extension can’t schedule background work.
