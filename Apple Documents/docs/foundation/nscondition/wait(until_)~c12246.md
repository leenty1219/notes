---
title: "wait(until:)"
path: /documentation/foundation/nscondition/wait(until:)
url: https://developer.apple.com/documentation/foundation/nscondition/wait(until:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# wait(until:)

*Instance Method*

Blocks the current thread until the condition is signaled or the specified time limit is reached.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func wait(until limit: Date) -> Bool
```

## Parameters

- `limit`: The time at which to wake up the thread if the condition has not been signaled.

## Return Value

[`true`](../../swift/true.md) if the condition was signaled; otherwise, [`false`](../../swift/false.md) if the time limit was reached.

## Discussion

You must lock the receiver prior to calling this method.

## See Also

### Related Documentation

- [`lock()`](../nslocking/lock().md) — Attempts to acquire a lock, blocking a thread’s execution until the lock can be acquired.

### Waiting for the Lock

- [`wait()`](wait().md) — Blocks the current thread until the condition is signaled.
