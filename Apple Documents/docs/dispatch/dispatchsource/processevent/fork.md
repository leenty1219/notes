---
title: "fork"
path: /documentation/dispatch/dispatchsource/processevent/fork
url: https://developer.apple.com/documentation/dispatch/dispatchsource/processevent/fork
kind: property
module: Dispatch
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# fork

*Type Property*

The process created one or more child processes.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
static let fork: DispatchSource.ProcessEvent
```

## See Also

### Process Event Flags

- [`all`](all.md) — All process-related events.
- [`exec`](exec.md) — The process became another executable image.
- [`exit`](exit.md) — The process has exited (perhaps cleanly, perhaps not).
- [`signal`](signal.md) — The process received a UNIX signal.
