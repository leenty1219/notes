---
title: "DISPATCH_PROC_SIGNAL"
path: /documentation/dispatch/dispatch_proc_signal
url: https://developer.apple.com/documentation/dispatch/dispatch_proc_signal
kind: var
module: Dispatch
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# DISPATCH_PROC_SIGNAL

*Global Variable*

The process received a UNIX signal.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var DISPATCH_PROC_SIGNAL: Int32 { get }
```

## See Also

### Process Event Flags

- [`DISPATCH_PROC_EXEC`](dispatch_proc_exec.md) — The process became another executable image.
- [`DISPATCH_PROC_EXIT`](dispatch_proc_exit.md) — The process has exited (perhaps cleanly, perhaps not).
- [`DISPATCH_PROC_FORK`](dispatch_proc_fork.md) — The process created one or more child processes.
