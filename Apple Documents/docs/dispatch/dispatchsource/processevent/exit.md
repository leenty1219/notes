---
title: "exit"
path: /documentation/dispatch/dispatchsource/processevent/exit
url: https://developer.apple.com/documentation/dispatch/dispatchsource/processevent/exit
kind: property
module: Dispatch
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# exit

*Type Property*

The process has exited (perhaps cleanly, perhaps not).

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
static let exit: DispatchSource.ProcessEvent
```

## See Also

### Process Event Flags

- [`all`](all.md) — All process-related events.
- [`exec`](exec.md) — The process became another executable image.
- [`fork`](fork.md) — The process created one or more child processes.
- [`signal`](signal.md) — The process received a UNIX signal.
