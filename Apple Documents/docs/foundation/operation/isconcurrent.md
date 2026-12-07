---
title: "isConcurrent"
path: /documentation/foundation/operation/isconcurrent
url: https://developer.apple.com/documentation/foundation/operation/isconcurrent
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# isConcurrent

*Instance Property*

A Boolean value indicating whether the operation executes its task asynchronously.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var isConcurrent: Bool { get }
```

## Discussion

Use the [`isAsynchronous`](isasynchronous.md) property instead.

The value of this property is [`true`](../../swift/true.md) for operations that run asynchronously with respect to the current thread or [`false`](../../swift/false.md) for operations that run synchronously on the current thread. The default value of this property is [`false`](../../swift/false.md).

In macOS 10.6 and later, operation queues ignore the value in this property and always start operations on a separate thread.

## See Also

### Getting the Operation Status

- [`isCancelled`](iscancelled.md) — A Boolean value indicating whether the operation has been cancelled
- [`isExecuting`](isexecuting.md) — A Boolean value indicating whether the operation is currently executing.
- [`isFinished`](isfinished.md) — A Boolean value indicating whether the operation has finished executing its task.
- [`isAsynchronous`](isasynchronous.md) — A Boolean value indicating whether the operation executes its task asynchronously.
- [`isReady`](isready.md) — A Boolean value indicating whether the operation can be performed now.
- [`name`](name.md) — The name of the operation.
