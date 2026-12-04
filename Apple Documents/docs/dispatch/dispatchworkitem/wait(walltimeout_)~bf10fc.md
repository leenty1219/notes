---
title: "wait(wallTimeout:)"
path: /documentation/dispatch/dispatchworkitem/wait(walltimeout:)
url: https://developer.apple.com/documentation/dispatch/dispatchworkitem/wait(walltimeout:)
kind: method
module: Dispatch
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS, visionOS, watchOS"
---

# wait(wallTimeout:)

*Instance Method*

Causes the caller to wait synchronously until the dispatch work item finishes executing, or until the specified time elapses.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS, visionOS, watchOS

```swift
func wait(wallTimeout: DispatchWallTime) -> DispatchTimeoutResult
```

## Parameters

- `wallTimeout`: The time at which to stop waiting for the dispatch item to finish. Specifying [`distantFuture`](../dispatchtime/distantfuture.md) is equivalent to calling the [`wait()`](wait().md) method.

## Return Value

[`DispatchTimeoutResult.success`](../dispatchtimeoutresult/success.md) if the method returned because the work item finished executing, or [`DispatchTimeoutResult.timedOut`](../dispatchtimeoutresult/timedout.md) if the timeout value was reached.

## Discussion

This method returns immediately if the current work item has already finished executing.

## See Also

### Waiting for the Completion of a Work Item

- [`wait()`](wait().md) — Causes the caller to wait synchronously until the dispatch work item finishes executing.
- [`wait(timeout:)`](wait(timeout_)~97af03.md) — Causes the caller to wait synchronously until the dispatch work item finishes executing, or until the specified time elapses.
- [`DispatchTime`](../dispatchtime.md) — A point in time relative to the default clock, with nanosecond precision.
- [`DispatchWallTime`](../dispatchwalltime.md) — An absolute point in time according to the wall clock, with microsecond precision.
