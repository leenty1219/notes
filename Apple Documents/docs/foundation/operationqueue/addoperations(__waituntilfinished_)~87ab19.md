---
title: "addOperations(_:waitUntilFinished:)"
path: /documentation/foundation/operationqueue/addoperations(_:waituntilfinished:)
url: https://developer.apple.com/documentation/foundation/operationqueue/addoperations(_:waituntilfinished:)
kind: method
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# addOperations(_:waitUntilFinished:)

*Instance Method*

Adds the specified operations to the queue.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func addOperations(_ ops: [Operation], waitUntilFinished wait: Bool)
```

## Parameters

- `ops`: The operations to be added to the queue.
- `wait`: If [`true`](../../swift/true.md), the current thread is blocked until all of the specified operations finish executing. If [`false`](../../swift/false.md), the operations are added to the queue and control returns immediately to the caller.

## Discussion

An operation object can be in at most one operation queue at a time and cannot be added if it is currently executing or finished. This method throws an `NSInvalidArgumentException` exception if any of those error conditions are true for any of the operations in the `ops` parameter.

Once added, the specified `operation` remains in the queue until its [`isFinished`](../operation/isfinished.md) method returns [`true`](../../swift/true.md).

## See Also

### Managing Operations in the Queue

- [`addOperation(_:)`](addoperation(__)-64o8a~4d620e.md) — Adds the specified operation to the receiver.
- [`addOperation(_:)`](addoperation(__)-5s294~a777db.md) — Wraps the specified block in an operation and adds it to the receiver.
- [`addBarrierBlock(_:)`](addbarrierblock(__)~7d75f9.md) — Invokes a block when the queue finishes all enqueued operations, and prevents subsequent operations from starting until the block has completed.
- [`cancelAllOperations()`](cancelalloperations().md) — Cancels all queued and executing operations.
- [`waitUntilAllOperationsAreFinished()`](waituntilalloperationsarefinished().md) — Blocks the current thread until all the receiver’s queued and executing operations finish executing.
- [`operations`](operations.md) — The operations currently in the queue. *(deprecated)*
- [`operationCount`](operationcount.md) — The number of operations currently in the queue. *(deprecated)*
