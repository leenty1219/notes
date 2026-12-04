---
title: "isRunning"
path: /documentation/foundation/process/isrunning
url: https://developer.apple.com/documentation/foundation/process/isrunning
kind: property
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# isRunning

*Instance Property*

A status that indicates whether the receiver is still running.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
var isRunning: Bool { get }
```

## Return Value

[`true`](../../swift/true.md) if the receiver is still running, otherwise [`false`](../../swift/false.md). [`false`](../../swift/false.md) means either the receiver could not run or it has terminated.

## See Also

### Related Documentation

- [`waitUntilExit()`](waituntilexit().md) — Blocks the process until the receiver is finished.
- [`launch()`](launch().md) — Launches the task represented by the receiver. *(deprecated)*
- [`terminate()`](terminate().md) — Sends a terminate signal to the receiver and all of its subtasks.

### Querying the process state

- [`terminationStatus`](terminationstatus.md) — The exit status the receiver’s executable returns.
- [`terminationReason`](terminationreason-swift.property.md) — The reason the system terminated the task.
