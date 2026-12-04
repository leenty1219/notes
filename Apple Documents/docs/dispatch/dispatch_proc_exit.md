---
title: "DISPATCH_PROC_EXIT"
path: /documentation/dispatch/dispatch_proc_exit
url: https://developer.apple.com/documentation/dispatch/dispatch_proc_exit
kind: var
module: Dispatch
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# DISPATCH_PROC_EXIT

*Global Variable*

The process has exited (perhaps cleanly, perhaps not).

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var DISPATCH_PROC_EXIT: UInt32 { get }
```

## See Also

### Process Event Flags

- [`DISPATCH_PROC_EXEC`](dispatch_proc_exec.md) — The process became another executable image.
- [`DISPATCH_PROC_FORK`](dispatch_proc_fork.md) — The process created one or more child processes.
- [`DISPATCH_PROC_SIGNAL`](dispatch_proc_signal.md) — The process received a UNIX signal.
