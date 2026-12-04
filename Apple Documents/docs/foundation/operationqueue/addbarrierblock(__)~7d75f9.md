---
title: "addBarrierBlock(_:)"
path: /documentation/foundation/operationqueue/addbarrierblock(_:)
url: https://developer.apple.com/documentation/foundation/operationqueue/addbarrierblock(_:)
kind: method
module: Foundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# addBarrierBlock(_:)

*Instance Method*

Invokes a block when the queue finishes all enqueued operations, and prevents subsequent operations from starting until the block has completed.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func addBarrierBlock(_ barrier: @escaping @Sendable () -> Void)
```

## Parameters

- `barrier`: The block to invoke after all currently enqueued operations have finished. Operations you add after the barrier block don’t start until the block has completed.

## Discussion

This method is similar to [`dispatch_barrier_async`](../../dispatch/dispatch_barrier_async.md).

## See Also

### Managing Operations in the Queue

- [`addOperation(_:)`](addoperation(__)-64o8a~4d620e.md) — Adds the specified operation to the receiver.
- [`addOperations(_:waitUntilFinished:)`](addoperations(__waituntilfinished_)~87ab19.md) — Adds the specified operations to the queue.
- [`addOperation(_:)`](addoperation(__)-5s294~a777db.md) — Wraps the specified block in an operation and adds it to the receiver.
- [`cancelAllOperations()`](cancelalloperations().md) — Cancels all queued and executing operations.
- [`waitUntilAllOperationsAreFinished()`](waituntilalloperationsarefinished().md) — Blocks the current thread until all the receiver’s queued and executing operations finish executing.
- [`operations`](operations.md) — The operations currently in the queue. *(deprecated)*
- [`operationCount`](operationcount.md) — The number of operations currently in the queue. *(deprecated)*
