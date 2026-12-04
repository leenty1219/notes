---
title: "wait(wallTimeout:)"
path: /documentation/dispatch/dispatchgroup/wait(walltimeout:)
url: https://developer.apple.com/documentation/dispatch/dispatchgroup/wait(walltimeout:)
kind: method
module: Dispatch
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# wait(wallTimeout:)

*Instance Method*

Waits synchronously for the previously submitted work to complete, and returns if the work is not completed before the specified timeout period has elapsed.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func wait(wallTimeout timeout: DispatchWallTime) -> DispatchTimeoutResult
```

## Parameters

- `timeout`: The latest time to wait for a group to complete.

## Return Value

[`DispatchTimeoutResult.timedOut`](../dispatchtimeoutresult/timedout.md) if the method returned due to a timeout, or [`DispatchTimeoutResult.success`](../dispatchtimeoutresult/success.md) if the tasks completed.

## See Also

### Waiting for Tasks to Finish Executing

- [`wait()`](wait().md) — Waits synchronously for the previously submitted work to finish.
- [`wait(timeout:)`](wait(timeout_)~97af03.md) — Waits synchronously for the previously submitted work to complete, and returns if the work is not completed before the specified timeout period has elapsed.
