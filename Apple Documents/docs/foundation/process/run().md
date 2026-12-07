---
title: "run()"
path: /documentation/foundation/process/run()
url: https://developer.apple.com/documentation/foundation/process/run()
kind: method
module: Foundation
platforms: "macOS 10.13+"
---

# run()

*Instance Method*

Runs the process with the current environment.

**Availability:** macOS 10.13+

```swift
func run() throws
```

## See Also

### Running and stopping

- [`interrupt()`](interrupt().md) — Sends an interrupt signal to the receiver and all of its subtasks.
- [`resume()`](resume().md) — Resumes execution of a suspended task.
- [`suspend()`](suspend().md) — Suspends execution of the receiver task.
- [`terminate()`](terminate().md) — Sends a terminate signal to the receiver and all of its subtasks.
- [`waitUntilExit()`](waituntilexit().md) — Blocks the process until the receiver is finished.
