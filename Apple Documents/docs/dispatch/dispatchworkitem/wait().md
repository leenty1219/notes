---
title: "wait()"
path: /documentation/dispatch/dispatchworkitem/wait()
url: https://developer.apple.com/documentation/dispatch/dispatchworkitem/wait()
kind: method
module: Dispatch
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS, visionOS, watchOS"
---

# wait()

*Instance Method*

Causes the caller to wait synchronously until the dispatch work item finishes executing.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS, visionOS, watchOS

```swift
func wait()
```

## Discussion

This method returns immediately if the current work item has already finished executing.

## See Also

### Waiting for the Completion of a Work Item

- [`wait(timeout:)`](wait(timeout_)~97af03.md) — Causes the caller to wait synchronously until the dispatch work item finishes executing, or until the specified time elapses.
- [`wait(wallTimeout:)`](wait(walltimeout_)~bf10fc.md) — Causes the caller to wait synchronously until the dispatch work item finishes executing, or until the specified time elapses.
- [`DispatchTime`](../dispatchtime.md) — A point in time relative to the default clock, with nanosecond precision.
- [`DispatchWallTime`](../dispatchwalltime.md) — An absolute point in time according to the wall clock, with microsecond precision.
