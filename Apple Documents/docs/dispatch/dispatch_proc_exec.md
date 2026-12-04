---
title: "DISPATCH_PROC_EXEC"
path: /documentation/dispatch/dispatch_proc_exec
url: https://developer.apple.com/documentation/dispatch/dispatch_proc_exec
kind: var
module: Dispatch
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# DISPATCH_PROC_EXEC

*Global Variable*

The process became another executable image.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var DISPATCH_PROC_EXEC: Int32 { get }
```

## Discussion

The process has become another executable image via an `exec` or `posix_spawn` function family call.

## See Also

### Process Event Flags

- [`DISPATCH_PROC_EXIT`](dispatch_proc_exit.md) — The process has exited (perhaps cleanly, perhaps not).
- [`DISPATCH_PROC_FORK`](dispatch_proc_fork.md) — The process created one or more child processes.
- [`DISPATCH_PROC_SIGNAL`](dispatch_proc_signal.md) — The process received a UNIX signal.
