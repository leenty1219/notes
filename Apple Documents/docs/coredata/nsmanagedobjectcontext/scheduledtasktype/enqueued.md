---
title: "NSManagedObjectContext.ScheduledTaskType.enqueued"
path: /documentation/coredata/nsmanagedobjectcontext/scheduledtasktype/enqueued
url: https://developer.apple.com/documentation/coredata/nsmanagedobjectcontext/scheduledtasktype/enqueued
kind: case
module: Core Data
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS, watchOS 8.0+"
---

# NSManagedObjectContext.ScheduledTaskType.enqueued

*Case*

The enqueued scheduled task type.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS, watchOS 8.0+

```swift
case enqueued
```

## Discussion

Enqueued tasks execute asynchronously on the context’s queue. An enqueued task encapsulates an autorelease pool and a call to [`processPendingChanges()`](../processpendingchanges().md), and its behavior is analogous to [`perform(_:)`](../perform(__)~91d546.md). The context’s queue executes tasks in the order you add them.

## See Also

### Scheduled Task Types

- [`NSManagedObjectContext.ScheduledTaskType.immediate`](immediate.md) — The immediate scheduled task type.
