---
title: "NSManagedObjectContext.ScheduledTaskType"
path: /documentation/coredata/nsmanagedobjectcontext/scheduledtasktype
url: https://developer.apple.com/documentation/coredata/nsmanagedobjectcontext/scheduledtasktype
kind: enum
module: Core Data
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS, watchOS 8.0+"
---

# NSManagedObjectContext.ScheduledTaskType

*Enumeration*

The different types of scheduled tasks.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS, watchOS 8.0+

```swift
enum ScheduledTaskType
```

## Topics

### Scheduled Task Types

- [`NSManagedObjectContext.ScheduledTaskType.enqueued`](scheduledtasktype/enqueued.md) — The enqueued scheduled task type.
- [`NSManagedObjectContext.ScheduledTaskType.immediate`](scheduledtasktype/immediate.md) — The immediate scheduled task type.

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.

## See Also

### Performing block operations

- [`perform(_:)`](perform(__)~91d546.md) — Asynchronously performs the specified closure on the context’s queue.
- [`perform(schedule:_:)`](perform(schedule___)~7cf0ad.md) — Submits a closure to the context’s queue for asynchronous execution.
- [`performAndWait(_:)`](performandwait(__)-ypye~3a0150.md) — Synchronously performs the specified closure on the context’s queue.
- [`performAndWait(_:)`](performandwait(__)-6aaf1~baa768.md) — Submits a closure to the context’s queue for synchronous execution.
