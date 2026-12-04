---
title: "wait(timeout:)"
path: /documentation/dispatch/dispatchsemaphore/wait(timeout:)
url: https://developer.apple.com/documentation/dispatch/dispatchsemaphore/wait(timeout:)
kind: method
module: Dispatch
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# wait(timeout:)

*Instance Method*

Waits for, or decrements, a semaphore.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func wait(timeout: DispatchTime) -> DispatchTimeoutResult
```

## Parameters

- `timeout`: The latest time to wait for a signal.

## Discussion

Decrement the counting semaphore. If the resulting value is less than zero, this function waits for a signal to occur before returning.

## See Also

### Blocking on the Semaphore

- [`wait()`](wait().md) — Waits for, or decrements, a semaphore.
- [`wait(wallTimeout:)`](wait(walltimeout_)~bf10fc.md) — Waits for, or decrements, a semaphore.
