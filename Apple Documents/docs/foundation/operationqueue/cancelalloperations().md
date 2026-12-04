---
title: "cancelAllOperations()"
path: /documentation/foundation/operationqueue/cancelalloperations()
url: https://developer.apple.com/documentation/foundation/operationqueue/cancelalloperations()
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# cancelAllOperations()

*Instance Method*

Cancels all queued and executing operations.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func cancelAllOperations()
```

## Discussion

This method calls the [`cancel()`](../operation/cancel().md) method on all operations currently in the queue.

Canceling the operations does not automatically remove them from the queue or stop those that are currently executing. For operations that are queued and waiting execution, the queue must still attempt to execute the operation before recognizing that it is canceled and moving it to the finished state. For operations that are already executing, the operation object itself must check for cancellation and stop what it is doing so that it can move to the finished state. In both cases, a finished (or canceled) operation is still given a chance to execute its completion block before it is removed from the queue.

## See Also

### Related Documentation

- [`cancel()`](../operation/cancel().md) — Advises the operation object that it should stop executing its task.

### Managing Operations in the Queue

- [`addOperation(_:)`](addoperation(__)-64o8a~4d620e.md) — Adds the specified operation to the receiver.
- [`addOperations(_:waitUntilFinished:)`](addoperations(__waituntilfinished_)~87ab19.md) — Adds the specified operations to the queue.
- [`addOperation(_:)`](addoperation(__)-5s294~a777db.md) — Wraps the specified block in an operation and adds it to the receiver.
- [`addBarrierBlock(_:)`](addbarrierblock(__)~7d75f9.md) — Invokes a block when the queue finishes all enqueued operations, and prevents subsequent operations from starting until the block has completed.
- [`waitUntilAllOperationsAreFinished()`](waituntilalloperationsarefinished().md) — Blocks the current thread until all the receiver’s queued and executing operations finish executing.
- [`operations`](operations.md) — The operations currently in the queue. *(deprecated)*
- [`operationCount`](operationcount.md) — The number of operations currently in the queue. *(deprecated)*
