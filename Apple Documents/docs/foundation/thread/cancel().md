---
title: "cancel()"
path: /documentation/foundation/thread/cancel()
url: https://developer.apple.com/documentation/foundation/thread/cancel()
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# cancel()

*Instance Method*

Changes the cancelled state of the receiver to indicate that it should exit.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func cancel()
```

## Discussion

The semantics of this method are the same as those used for [`Operation`](../operation.md). This method sets state information in the receiver that is then reflected by the [`isCancelled`](iscancelled.md) property. Threads that support cancellation should periodically call the [`isCancelled`](iscancelled.md) method to determine if the thread has in fact been cancelled, and exit if it has been.

For more information about cancellation and operation objects, see [`Operation`](../operation.md).

## See Also

### Related Documentation

- [`isCancelled`](iscancelled.md) — A Boolean value that indicates whether the receiver is cancelled.

### Stopping a Thread

- [`sleep(until:)`](sleep(until_)~c8fcce.md) — Blocks the current thread until the time specified.
- [`sleep(forTimeInterval:)`](sleep(fortimeinterval_)~10d500.md) — Sleeps the thread for a given time interval.
- [`exit()`](exit().md) — Terminates the current thread.
