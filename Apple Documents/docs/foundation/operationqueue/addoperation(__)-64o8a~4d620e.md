---
title: "addOperation(_:)"
path: /documentation/foundation/operationqueue/addoperation(_:)-64o8a
url: https://developer.apple.com/documentation/foundation/operationqueue/addoperation(_:)-64o8a
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# addOperation(_:)

*Instance Method*

Adds the specified operation to the receiver.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func addOperation(_ op: Operation)
```

## Parameters

- `op`: The operation to be added to the queue.

## Discussion

Once added, the specified operation remains in the queue until it finishes executing.

> **Important**
>
>  An operation object can be in at most one operation queue at a time and this method throws an [`invalidArgumentException`](../nsexceptionname/invalidargumentexception.md) exception if the operation is already in another queue. Similarly, this method throws an [`invalidArgumentException`](../nsexceptionname/invalidargumentexception.md) exception if the operation is currently executing or has already finished executing.

## See Also

### Related Documentation

- [`cancel()`](../operation/cancel().md) — Advises the operation object that it should stop executing its task.
- [`isExecuting`](../operation/isexecuting.md) — A Boolean value indicating whether the operation is currently executing.

### Managing Operations in the Queue

- [`addOperations(_:waitUntilFinished:)`](addoperations(__waituntilfinished_)~87ab19.md) — Adds the specified operations to the queue.
- [`addOperation(_:)`](addoperation(__)-5s294~a777db.md) — Wraps the specified block in an operation and adds it to the receiver.
- [`addBarrierBlock(_:)`](addbarrierblock(__)~7d75f9.md) — Invokes a block when the queue finishes all enqueued operations, and prevents subsequent operations from starting until the block has completed.
- [`cancelAllOperations()`](cancelalloperations().md) — Cancels all queued and executing operations.
- [`waitUntilAllOperationsAreFinished()`](waituntilalloperationsarefinished().md) — Blocks the current thread until all the receiver’s queued and executing operations finish executing.
- [`operations`](operations.md) — The operations currently in the queue. *(deprecated)*
- [`operationCount`](operationcount.md) — The number of operations currently in the queue. *(deprecated)*
