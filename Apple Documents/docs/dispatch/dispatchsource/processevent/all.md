---
title: "all"
path: /documentation/dispatch/dispatchsource/processevent/all
url: https://developer.apple.com/documentation/dispatch/dispatchsource/processevent/all
kind: property
module: Dispatch
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# all

*Type Property*

All process-related events.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
static let all: DispatchSource.ProcessEvent
```

## See Also

### Process Event Flags

- [`exec`](exec.md) — The process became another executable image.
- [`exit`](exit.md) — The process has exited (perhaps cleanly, perhaps not).
- [`fork`](fork.md) — The process created one or more child processes.
- [`signal`](signal.md) — The process received a UNIX signal.
