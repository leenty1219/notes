---
title: "signal"
path: /documentation/dispatch/dispatchsource/processevent/signal
url: https://developer.apple.com/documentation/dispatch/dispatchsource/processevent/signal
kind: property
module: Dispatch
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# signal

*Type Property*

The process received a UNIX signal.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
static let signal: DispatchSource.ProcessEvent
```

## See Also

### Process Event Flags

- [`all`](all.md) — All process-related events.
- [`exec`](exec.md) — The process became another executable image.
- [`exit`](exit.md) — The process has exited (perhaps cleanly, perhaps not).
- [`fork`](fork.md) — The process created one or more child processes.
