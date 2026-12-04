---
title: "isCancelled"
path: /documentation/foundation/thread/iscancelled
url: https://developer.apple.com/documentation/foundation/thread/iscancelled
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# isCancelled

*Instance Property*

A Boolean value that indicates whether the receiver is cancelled.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var isCancelled: Bool { get }
```

## Discussion

[`true`](../../swift/true.md) if the receiver has been cancelled, otherwise [`false`](../../swift/false.md).

If your thread supports cancellation, it should check this property periodically and exit if it ever returns [`true`](../../swift/true.md).

## See Also

### Related Documentation

- [`cancel()`](cancel().md) — Changes the cancelled state of the receiver to indicate that it should exit.

### Determining the Thread’s Execution State

- [`isExecuting`](isexecuting.md) — A Boolean value that indicates whether the receiver is executing.
- [`isFinished`](isfinished.md) — A Boolean value that indicates whether the receiver has finished execution.
