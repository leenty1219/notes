---
title: "addOperation(_:)"
path: /documentation/foundation/operationqueue/addoperation(_:)-5s294
url: https://developer.apple.com/documentation/foundation/operationqueue/addoperation(_:)-5s294
kind: method
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# addOperation(_:)

*Instance Method*

Wraps the specified block in an operation and adds it to the receiver.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func addOperation(_ block: @escaping @Sendable () -> Void)
```

## Parameters

- `block`: The block to execute from the operation. The block takes no parameters and has no return value.

## Discussion

This method adds a single block to the receiver by first wrapping it in an operation object. You should not attempt to get a reference to the newly created operation object or determine its type information.

## See Also

### Related Documentation

- [`cancel()`](../operation/cancel().md) — Advises the operation object that it should stop executing its task.
- [`isExecuting`](../operation/isexecuting.md) — A Boolean value indicating whether the operation is currently executing.

### Managing Operations in the Queue

- [`addOperation(_:)`](addoperation(__)-64o8a~4d620e.md) — Adds the specified operation to the receiver.
- [`addOperations(_:waitUntilFinished:)`](addoperations(__waituntilfinished_)~87ab19.md) — Adds the specified operations to the queue.
- [`addBarrierBlock(_:)`](addbarrierblock(__)~7d75f9.md) — Invokes a block when the queue finishes all enqueued operations, and prevents subsequent operations from starting until the block has completed.
- [`cancelAllOperations()`](cancelalloperations().md) — Cancels all queued and executing operations.
- [`waitUntilAllOperationsAreFinished()`](waituntilalloperationsarefinished().md) — Blocks the current thread until all the receiver’s queued and executing operations finish executing.
- [`operations`](operations.md) — The operations currently in the queue. *(deprecated)*
- [`operationCount`](operationcount.md) — The number of operations currently in the queue. *(deprecated)*
