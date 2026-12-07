---
title: "resume()"
path: /documentation/foundation/process/resume()
url: https://developer.apple.com/documentation/foundation/process/resume()
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# resume()

*Instance Method*

Resumes execution of a suspended task.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func resume() -> Bool
```

## Return Value

[`true`](../../swift/true.md) if the receiver was able to resume execution, [`false`](../../swift/false.md) otherwise.

## Discussion

If the system sent multiple [`suspend()`](suspend().md) messages to the receiver, an equal number of [`resume()`](resume().md) messages must be sent before the task resumes execution.

## See Also

### Running and stopping

- [`run()`](run().md) — Runs the process with the current environment.
- [`interrupt()`](interrupt().md) — Sends an interrupt signal to the receiver and all of its subtasks.
- [`suspend()`](suspend().md) — Suspends execution of the receiver task.
- [`terminate()`](terminate().md) — Sends a terminate signal to the receiver and all of its subtasks.
- [`waitUntilExit()`](waituntilexit().md) — Blocks the process until the receiver is finished.
