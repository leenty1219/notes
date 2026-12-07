---
title: "perform(_:)"
path: /documentation/coredata/nsmanagedobjectcontext/perform(_:)
url: https://developer.apple.com/documentation/coredata/nsmanagedobjectcontext/perform(_:)
kind: method
module: Core Data
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# perform(_:)

*Instance Method*

Asynchronously performs the specified closure on the context’s queue.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func perform(_ block: @escaping @Sendable () -> Void)
```

## Parameters

- `block`: The closure to perform.

## Mentioned in

- [Using Core Data in the background](../using-core-data-in-the-background.md)

## Discussion

This method encapsulates an autorelease pool and a call to [`processPendingChanges()`](processpendingchanges().md).

## See Also

### Performing block operations

- [`perform(schedule:_:)`](perform(schedule___)~7cf0ad.md) — Submits a closure to the context’s queue for asynchronous execution.
- [`performAndWait(_:)`](performandwait(__)-ypye~3a0150.md) — Synchronously performs the specified closure on the context’s queue.
- [`performAndWait(_:)`](performandwait(__)-6aaf1~baa768.md) — Submits a closure to the context’s queue for synchronous execution.
- [`NSManagedObjectContext.ScheduledTaskType`](scheduledtasktype.md) — The different types of scheduled tasks.
