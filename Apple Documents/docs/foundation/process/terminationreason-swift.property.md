---
title: "terminationReason"
path: /documentation/foundation/process/terminationreason-swift.property
url: https://developer.apple.com/documentation/foundation/process/terminationreason-swift.property
kind: property
module: Foundation
platforms: "macOS 10.6+"
---

# terminationReason

*Instance Property*

The reason the system terminated the task.

**Availability:** macOS 10.6+

```swift
var terminationReason: Process.TerminationReason { get }
```

## Return Value

The termination status. The possible values are described in [`Process.TerminationReason`](terminationreason-swift.enum.md).

## See Also

### Querying the process state

- [`isRunning`](isrunning.md) — A status that indicates whether the receiver is still running.
- [`terminationStatus`](terminationstatus.md) — The exit status the receiver’s executable returns.
