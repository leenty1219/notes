---
title: "state"
path: /documentation/corelocation/clmonitoringevent/state
url: https://developer.apple.com/documentation/corelocation/clmonitoringevent/state
kind: property
module: Core Location
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+"
---

# state

*Instance Property*

The state of the condition at the time of the event.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+

```occ
@property (nonatomic, readonly) CLMonitoringState state;
```

## See Also

### Event properties

- [`date`](date.md) — The date the event occurs.
- [`identifier`](identifier.md) — A string that represents the identifier of a monitored condition.
- [`refinement`](refinement.md) — An optional instance of a condition that represents the most specific condition to that this event can apply to.
- [`CLMonitoringState`](../clmonitoringstate.md) — Values that represent the current state of a monitoring condition.
