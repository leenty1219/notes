---
title: "wait(wallTimeout:)"
path: /documentation/dispatch/dispatchsemaphore/wait(walltimeout:)
url: https://developer.apple.com/documentation/dispatch/dispatchsemaphore/wait(walltimeout:)
kind: method
module: Dispatch
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# wait(wallTimeout:)

*Instance Method*

Waits for, or decrements, a semaphore.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func wait(wallTimeout: DispatchWallTime) -> DispatchTimeoutResult
```

## Parameters

- `wallTimeout`: The latest time to wait for a signal.

## Discussion

Decrement the counting semaphore. If the resulting value is less than zero, this function waits for a signal to occur before returning.

## See Also

### Blocking on the Semaphore

- [`wait()`](wait().md) — Waits for, or decrements, a semaphore.
- [`wait(timeout:)`](wait(timeout_)~97af03.md) — Waits for, or decrements, a semaphore.
