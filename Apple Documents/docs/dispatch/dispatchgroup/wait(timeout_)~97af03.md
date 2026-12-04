---
title: "wait(timeout:)"
path: /documentation/dispatch/dispatchgroup/wait(timeout:)
url: https://developer.apple.com/documentation/dispatch/dispatchgroup/wait(timeout:)
kind: method
module: Dispatch
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# wait(timeout:)

*Instance Method*

Waits synchronously for the previously submitted work to complete, and returns if the work is not completed before the specified timeout period has elapsed.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func wait(timeout: DispatchTime) -> DispatchTimeoutResult
```

## Parameters

- `timeout`: The latest time to wait for a group to complete.

## Return Value

A result value indicating whether the method returned due to a timeout.

## See Also

### Waiting for Tasks to Finish Executing

- [`wait()`](wait().md) — Waits synchronously for the previously submitted work to finish.
- [`wait(wallTimeout:)`](wait(walltimeout_)~bf10fc.md) — Waits synchronously for the previously submitted work to complete, and returns if the work is not completed before the specified timeout period has elapsed.
