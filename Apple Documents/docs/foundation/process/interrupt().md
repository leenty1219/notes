---
title: "interrupt()"
path: /documentation/foundation/process/interrupt()
url: https://developer.apple.com/documentation/foundation/process/interrupt()
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# interrupt()

*Instance Method*

Sends an interrupt signal to the receiver and all of its subtasks.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func interrupt()
```

## Discussion

If the task terminates as a result, which is the default behavior, an [`didTerminateNotification`](didterminatenotification.md) gets sent to the default notification center. This method has no effect if the receiver was already launched and has already finished executing. If the system hasn’t launched the receiver, this method raises an `NSInvalidArgumentException`.

It isn’t always possible to interrupt the receiver because it might be ignoring the interrupt signal. The [`interrupt()`](interrupt().md) method sends `SIGINT`.

## See Also

### Running and stopping

- [`run()`](run().md) — Runs the process with the current environment.
- [`resume()`](resume().md) — Resumes execution of a suspended task.
- [`suspend()`](suspend().md) — Suspends execution of the receiver task.
- [`terminate()`](terminate().md) — Sends a terminate signal to the receiver and all of its subtasks.
- [`waitUntilExit()`](waituntilexit().md) — Blocks the process until the receiver is finished.
