---
title: "performAndWait(_:)"
path: /documentation/coredata/nsmanagedobjectcontext/performandwait(_:)-6aaf1
url: https://developer.apple.com/documentation/coredata/nsmanagedobjectcontext/performandwait(_:)-6aaf1
kind: method
module: Core Data
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS, watchOS 8.0+"
---

# performAndWait(_:)

*Instance Method*

Submits a closure to the context’s queue for synchronous execution.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS, watchOS 8.0+

```swift
@preconcurrency nonisolated func performAndWait<T>(_ block: @Sendable () throws -> T) rethrows -> T
```

## Parameters

- `block`: The closure to perform.

## Discussion

This method supports *reentrancy* — meaning it’s safe to call the method again, from within the closure, before the previous invocation completes.

## See Also

### Performing block operations

- [`perform(_:)`](perform(__)~91d546.md) — Asynchronously performs the specified closure on the context’s queue.
- [`perform(schedule:_:)`](perform(schedule___)~7cf0ad.md) — Submits a closure to the context’s queue for asynchronous execution.
- [`performAndWait(_:)`](performandwait(__)-ypye~3a0150.md) — Synchronously performs the specified closure on the context’s queue.
- [`NSManagedObjectContext.ScheduledTaskType`](scheduledtasktype.md) — The different types of scheduled tasks.
