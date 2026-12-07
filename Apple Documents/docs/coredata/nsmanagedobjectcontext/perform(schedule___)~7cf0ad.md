---
title: "perform(schedule:_:)"
path: /documentation/coredata/nsmanagedobjectcontext/perform(schedule:_:)
url: https://developer.apple.com/documentation/coredata/nsmanagedobjectcontext/perform(schedule:_:)
kind: method
module: Core Data
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS, watchOS 8.0+"
---

# perform(schedule:_:)

*Instance Method*

Submits a closure to the context’s queue for asynchronous execution.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS, watchOS 8.0+

```swift
@preconcurrency nonisolated func perform<T>(schedule: NSManagedObjectContext.ScheduledTaskType = .immediate, _ block: @escaping @Sendable () throws -> T) async rethrows -> T
```

## Parameters

- `schedule`: The required execution schedule. For more information, see [`NSManagedObjectContext.ScheduledTaskType`](scheduledtasktype.md).
- `block`: The closure to perform.

## See Also

### Performing block operations

- [`perform(_:)`](perform(__)~91d546.md) — Asynchronously performs the specified closure on the context’s queue.
- [`performAndWait(_:)`](performandwait(__)-ypye~3a0150.md) — Synchronously performs the specified closure on the context’s queue.
- [`performAndWait(_:)`](performandwait(__)-6aaf1~baa768.md) — Submits a closure to the context’s queue for synchronous execution.
- [`NSManagedObjectContext.ScheduledTaskType`](scheduledtasktype.md) — The different types of scheduled tasks.
