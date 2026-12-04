---
title: "DISPATCH_PROC_FORK"
path: /documentation/dispatch/dispatch_proc_fork
url: https://developer.apple.com/documentation/dispatch/dispatch_proc_fork
kind: var
module: Dispatch
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# DISPATCH_PROC_FORK

*Global Variable*

The process created one or more child processes.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var DISPATCH_PROC_FORK: Int32 { get }
```

## See Also

### Process Event Flags

- [`DISPATCH_PROC_EXEC`](dispatch_proc_exec.md) — The process became another executable image.
- [`DISPATCH_PROC_EXIT`](dispatch_proc_exit.md) — The process has exited (perhaps cleanly, perhaps not).
- [`DISPATCH_PROC_SIGNAL`](dispatch_proc_signal.md) — The process received a UNIX signal.
