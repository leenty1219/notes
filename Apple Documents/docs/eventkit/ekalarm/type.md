---
title: "type"
path: /documentation/eventkit/ekalarm/type
url: https://developer.apple.com/documentation/eventkit/ekalarm/type
kind: property
module: EventKit
platforms: "macOS 10.8+"
---

# type

*Instance Property*

The type of action to trigger when the alarm fires.

**Availability:** macOS 10.8+

```swift
var type: EKAlarmType { get }
```

## Discussion

To set the type of alarm, define one of [`emailAddress`](emailaddress.md), [`soundName`](soundname.md), or [`url`](url.md).

## See Also

### Triggering Alarm Actions

- [`EKAlarmType`](../ekalarmtype.md) — A value that specifies what type of action occurs when the alarm triggers.
- [`emailAddress`](emailaddress.md) — The recipient of an email to send when the alarm triggers.
- [`soundName`](soundname.md) — The name of the sound to play when the alarm triggers.
