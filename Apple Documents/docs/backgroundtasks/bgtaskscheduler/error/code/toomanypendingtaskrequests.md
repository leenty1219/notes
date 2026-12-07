---
title: "BGTaskScheduler.Error.Code.tooManyPendingTaskRequests"
path: /documentation/backgroundtasks/bgtaskscheduler/error/code/toomanypendingtaskrequests
url: https://developer.apple.com/documentation/backgroundtasks/bgtaskscheduler/error/code/toomanypendingtaskrequests
kind: case
module: Background Tasks
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, tvOS 13.0+, visionOS 1.0+"
---

# BGTaskScheduler.Error.Code.tooManyPendingTaskRequests

*Case*

A task scheduling error that indicates there are too many pending tasks of the type requested.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, tvOS 13.0+, visionOS 1.0+

```swift
case tooManyPendingTaskRequests
```

## Discussion

Try canceling some existing task requests and then resubmit the request that failed.

## See Also

### Identifying an error

- [`BGTaskScheduler.Error.Code.notPermitted`](notpermitted.md) — A task scheduling error that indicates the app isn’t permitted to launch the task.
- [`BGTaskScheduler.Error.Code.unavailable`](unavailable.md) — A task scheduling error that indicates the app or extension can’t schedule background work.
- [`BGTaskScheduler.Error.Code.immediateRunIneligible`](immediaterunineligible.md) — A task scheduling error that indicates a task request didn’t run immediately due to system conditions.
