---
title: "operationCount"
path: /documentation/foundation/operationqueue/operationcount
url: https://developer.apple.com/documentation/foundation/operationqueue/operationcount
kind: property
module: Foundation
platforms: "iOS 4.0+ (deprecated 27.2), iPadOS 4.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.6+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)"
---

# operationCount

*Instance Property*

The number of operations currently in the queue.

**Availability:** iOS 4.0+ (deprecated 27.2), iPadOS 4.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.6+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)

```swift
var operationCount: Int { get }
```

## Discussion

Because the number of operations in the queue changes as those operations finish executing, the value returned by this property reflects the instantaneous number of operations at the time the property was accessed. By the time you use the value, the actual number of operations may be different. As a result, do not use this value for object enumerations or other precise calculations.

You may monitor changes to the value of this property using [Key-value observing](https://developer.apple.com/library/archive/documentation/General/Conceptual/DevPedia-CocoaCore/KVO.html#//apple_ref/doc/uid/TP40008195-CH16). Configure an observer to monitor the [`operationCount`](operationcount.md) key path of the operation queue.

## See Also

### Managing Operations in the Queue

- [`addOperation(_:)`](addoperation(__)-64o8a~4d620e.md) — Adds the specified operation to the receiver.
- [`addOperations(_:waitUntilFinished:)`](addoperations(__waituntilfinished_)~87ab19.md) — Adds the specified operations to the queue.
- [`addOperation(_:)`](addoperation(__)-5s294~a777db.md) — Wraps the specified block in an operation and adds it to the receiver.
- [`addBarrierBlock(_:)`](addbarrierblock(__)~7d75f9.md) — Invokes a block when the queue finishes all enqueued operations, and prevents subsequent operations from starting until the block has completed.
- [`cancelAllOperations()`](cancelalloperations().md) — Cancels all queued and executing operations.
- [`waitUntilAllOperationsAreFinished()`](waituntilalloperationsarefinished().md) — Blocks the current thread until all the receiver’s queued and executing operations finish executing.
- [`operations`](operations.md) — The operations currently in the queue. *(deprecated)*
