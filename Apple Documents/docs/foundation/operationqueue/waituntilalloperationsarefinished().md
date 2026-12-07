---
title: "waitUntilAllOperationsAreFinished()"
path: /documentation/foundation/operationqueue/waituntilalloperationsarefinished()
url: https://developer.apple.com/documentation/foundation/operationqueue/waituntilalloperationsarefinished()
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# waitUntilAllOperationsAreFinished()

*Instance Method*

Blocks the current thread until all the receiver’s queued and executing operations finish executing.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func waitUntilAllOperationsAreFinished()
```

## Discussion

When called, this method blocks the current thread and waits for the receiver’s current and queued operations to finish executing. While the current thread is blocked, the receiver continues to launch already queued operations and monitor those that are executing. During this time, the current thread cannot add operations to the queue, but other threads may. Once all of the pending operations are finished, this method returns.

If there are no operations in the queue, this method returns immediately.

## See Also

### Managing Operations in the Queue

- [`addOperation(_:)`](addoperation(__)-64o8a~4d620e.md) — Adds the specified operation to the receiver.
- [`addOperations(_:waitUntilFinished:)`](addoperations(__waituntilfinished_)~87ab19.md) — Adds the specified operations to the queue.
- [`addOperation(_:)`](addoperation(__)-5s294~a777db.md) — Wraps the specified block in an operation and adds it to the receiver.
- [`addBarrierBlock(_:)`](addbarrierblock(__)~7d75f9.md) — Invokes a block when the queue finishes all enqueued operations, and prevents subsequent operations from starting until the block has completed.
- [`cancelAllOperations()`](cancelalloperations().md) — Cancels all queued and executing operations.
- [`operations`](operations.md) — The operations currently in the queue. *(deprecated)*
- [`operationCount`](operationcount.md) — The number of operations currently in the queue. *(deprecated)*
