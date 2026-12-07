---
title: "terminate()"
path: /documentation/foundation/process/terminate()
url: https://developer.apple.com/documentation/foundation/process/terminate()
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# terminate()

*Instance Method*

Sends a terminate signal to the receiver and all of its subtasks.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func terminate()
```

## Discussion

If the task terminates as a result, which is the default behavior, an [`didTerminateNotification`](didterminatenotification.md) gets sent to the default notification center. This method has no effect if the receiver was already launched and has already finished executing. If the receiver hasn’t been launched yet, this method raises an `NSInvalidArgumentException`.

It’s not always possible to terminate the receiver because it might be ignoring the terminate signal. The [`terminate()`](terminate().md) method sends `SIGTERM`.

## See Also

### Related Documentation

- [`launch()`](launch().md) — Launches the task represented by the receiver. *(deprecated)*
- [`launchedProcess(launchPath:arguments:)`](launchedprocess(launchpath_arguments_)~e9602f.md) — Creates and launches a task with a specified executable and arguments. *(deprecated)*
- [`terminationStatus`](terminationstatus.md) — The exit status the receiver’s executable returns.

### Running and stopping

- [`run()`](run().md) — Runs the process with the current environment.
- [`interrupt()`](interrupt().md) — Sends an interrupt signal to the receiver and all of its subtasks.
- [`resume()`](resume().md) — Resumes execution of a suspended task.
- [`suspend()`](suspend().md) — Suspends execution of the receiver task.
- [`waitUntilExit()`](waituntilexit().md) — Blocks the process until the receiver is finished.
