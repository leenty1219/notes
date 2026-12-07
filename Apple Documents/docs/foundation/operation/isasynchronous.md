---
title: "isAsynchronous"
path: /documentation/foundation/operation/isasynchronous
url: https://developer.apple.com/documentation/foundation/operation/isasynchronous
kind: property
module: Foundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# isAsynchronous

*Instance Property*

A Boolean value indicating whether the operation executes its task asynchronously.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var isAsynchronous: Bool { get }
```

## Discussion

The value of this property is [`true`](../../swift/true.md) for operations that run asynchronously with respect to the current thread or [`false`](../../swift/false.md) for operations that run synchronously on the current thread. The default value of this property is [`false`](../../swift/false.md).

When implementing an asynchronous operation object, you must implement this property and return [`true`](../../swift/true.md). For more information about how to implement an asynchronous operation, see [Asynchronous Versus Synchronous Operations](../operation.md#Asynchronous-Versus-Synchronous-Operations).

## See Also

### Getting the Operation Status

- [`isCancelled`](iscancelled.md) — A Boolean value indicating whether the operation has been cancelled
- [`isExecuting`](isexecuting.md) — A Boolean value indicating whether the operation is currently executing.
- [`isFinished`](isfinished.md) — A Boolean value indicating whether the operation has finished executing its task.
- [`isConcurrent`](isconcurrent.md) — A Boolean value indicating whether the operation executes its task asynchronously.
- [`isReady`](isready.md) — A Boolean value indicating whether the operation can be performed now.
- [`name`](name.md) — The name of the operation.
