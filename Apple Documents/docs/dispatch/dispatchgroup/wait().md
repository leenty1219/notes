---
title: "wait()"
path: /documentation/dispatch/dispatchgroup/wait()
url: https://developer.apple.com/documentation/dispatch/dispatchgroup/wait()
kind: method
module: Dispatch
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# wait()

*Instance Method*

Waits synchronously for the previously submitted work to finish.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func wait()
```

## See Also

### Waiting for Tasks to Finish Executing

- [`wait(timeout:)`](wait(timeout_)~97af03.md) — Waits synchronously for the previously submitted work to complete, and returns if the work is not completed before the specified timeout period has elapsed.
- [`wait(wallTimeout:)`](wait(walltimeout_)~bf10fc.md) — Waits synchronously for the previously submitted work to complete, and returns if the work is not completed before the specified timeout period has elapsed.
