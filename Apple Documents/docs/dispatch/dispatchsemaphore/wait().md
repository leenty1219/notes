---
title: "wait()"
path: /documentation/dispatch/dispatchsemaphore/wait()
url: https://developer.apple.com/documentation/dispatch/dispatchsemaphore/wait()
kind: method
module: Dispatch
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# wait()

*Instance Method*

Waits for, or decrements, a semaphore.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func wait()
```

## Discussion

Decrement the counting semaphore. If the resulting value is less than zero, this function waits for a signal to occur before returning.

## See Also

### Blocking on the Semaphore

- [`wait(timeout:)`](wait(timeout_)~97af03.md) — Waits for, or decrements, a semaphore.
- [`wait(wallTimeout:)`](wait(walltimeout_)~bf10fc.md) — Waits for, or decrements, a semaphore.
