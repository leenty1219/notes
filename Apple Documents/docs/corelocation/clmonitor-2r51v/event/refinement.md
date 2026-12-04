---
title: "refinement"
path: /documentation/corelocation/clmonitor-2r51v/event/refinement
url: https://developer.apple.com/documentation/corelocation/clmonitor-2r51v/event/refinement
kind: property
module: Core Location
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+"
---

# refinement

*Instance Property*

An optional instance of a condition that represents the most specific condition that this event can apply to.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+

```swift
let refinement: (any CLCondition)?
```

## See Also

### Event characteristics

- [`date`](date.md) — A date indicating the time of the event.
- [`identifier`](identifier.md) — A string that identifies the event.
- [`state`](state-swift.property.md) — The event’s state.
