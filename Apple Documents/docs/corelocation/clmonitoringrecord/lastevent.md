---
title: "lastEvent"
path: /documentation/corelocation/clmonitoringrecord/lastevent
url: https://developer.apple.com/documentation/corelocation/clmonitoringrecord/lastevent
kind: property
module: Core Location
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+"
---

# lastEvent

*Instance Property*

An object that contains the specifics of the most recent event.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+

```occ
@property (strong, readonly) CLMonitoringEvent * lastEvent;
```

## Discussion

This includes the state, the date, and the specifics of the condition, if applicable.

## See Also

### Event properties

- [`condition`](condition.md) — The condition that the framework is monitoring events for.
