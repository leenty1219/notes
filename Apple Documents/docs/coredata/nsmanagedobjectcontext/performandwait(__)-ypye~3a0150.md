---
title: "performAndWait(_:)"
path: /documentation/coredata/nsmanagedobjectcontext/performandwait(_:)-ypye
url: https://developer.apple.com/documentation/coredata/nsmanagedobjectcontext/performandwait(_:)-ypye
kind: method
module: Core Data
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# performAndWait(_:)

*Instance Method*

Synchronously performs the specified closure on the context’s queue.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func performAndWait(_ block: @Sendable () -> Void)
```

## Parameters

- `block`: The closure to perform.

## Mentioned in

- [Using Core Data in the background](../using-core-data-in-the-background.md)

## Discussion

This method supports *reentrancy* — meaning it’s safe to call the method again, from within the closure, before the previous invocation completes.

## See Also

### Performing block operations

- [`perform(_:)`](perform(__)~91d546.md) — Asynchronously performs the specified closure on the context’s queue.
- [`perform(schedule:_:)`](perform(schedule___)~7cf0ad.md) — Submits a closure to the context’s queue for asynchronous execution.
- [`performAndWait(_:)`](performandwait(__)-6aaf1~baa768.md) — Submits a closure to the context’s queue for synchronous execution.
- [`NSManagedObjectContext.ScheduledTaskType`](scheduledtasktype.md) — The different types of scheduled tasks.
