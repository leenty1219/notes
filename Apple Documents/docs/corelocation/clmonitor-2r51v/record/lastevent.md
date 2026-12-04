---
title: "lastEvent"
path: /documentation/corelocation/clmonitor-2r51v/record/lastevent
url: https://developer.apple.com/documentation/corelocation/clmonitor-2r51v/record/lastevent
kind: property
module: Core Location
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+"
---

# lastEvent

*Instance Property*

The most recent event the monitor records.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+

```swift
let lastEvent: CLMonitor.Event
```

## Discussion

The event record contains the specifics of the most recent event, including its state, date, and the specifics of the condition, if applicable.

## See Also

### Record characteristics

- [`condition`](condition.md) — The condition that the framework is monitoring for.
