---
title: "state"
path: /documentation/corelocation/clmonitor-2r51v/event/state-swift.property
url: https://developer.apple.com/documentation/corelocation/clmonitor-2r51v/event/state-swift.property
kind: property
module: Core Location
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+"
---

# state

*Instance Property*

The event’s state.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+

```swift
var state: CLMonitor.Event.State { get }
```

## See Also

### Event characteristics

- [`date`](date.md) — A date indicating the time of the event.
- [`identifier`](identifier.md) — A string that identifies the event.
- [`refinement`](refinement.md) — An optional instance of a condition that represents the most specific condition that this event can apply to.
