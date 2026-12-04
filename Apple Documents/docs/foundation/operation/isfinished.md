---
title: "isFinished"
path: /documentation/foundation/operation/isfinished
url: https://developer.apple.com/documentation/foundation/operation/isfinished
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# isFinished

*Instance Property*

A Boolean value indicating whether the operation has finished executing its task.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var isFinished: Bool { get }
```

## Discussion

The value of this property is [`true`](../../swift/true.md) if the operation has finished its main task or [`false`](../../swift/false.md) if it is executing that task or has not yet started it.

When implementing a concurrent operation object, you must override the implementation of this property so that you can return the finished state of your operation. In your custom implementation, you must generate KVO notifications for the `isFinished` key path whenever the finished state of your operation object changes. For more information about manually generating KVO notifications, see [Key-Value Observing Programming Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/KeyValueObserving/KeyValueObserving.html#//apple_ref/doc/uid/10000177i).

You do not need to reimplement this property for nonconcurrent operations.

## See Also

### Getting the Operation Status

- [`isCancelled`](iscancelled.md) — A Boolean value indicating whether the operation has been cancelled
- [`isExecuting`](isexecuting.md) — A Boolean value indicating whether the operation is currently executing.
- [`isConcurrent`](isconcurrent.md) — A Boolean value indicating whether the operation executes its task asynchronously.
- [`isAsynchronous`](isasynchronous.md) — A Boolean value indicating whether the operation executes its task asynchronously.
- [`isReady`](isready.md) — A Boolean value indicating whether the operation can be performed now.
- [`name`](name.md) — The name of the operation.
