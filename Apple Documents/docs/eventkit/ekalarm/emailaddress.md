---
title: "emailAddress"
path: /documentation/eventkit/ekalarm/emailaddress
url: https://developer.apple.com/documentation/eventkit/ekalarm/emailaddress
kind: property
module: EventKit
platforms: "macOS 10.8+"
---

# emailAddress

*Instance Property*

The recipient of an email to send when the alarm triggers.

**Availability:** macOS 10.8+

```swift
var emailAddress: String? { get set }
```

## Mentioned in

- [Setting an alarm](../setting-an-alarm.md)

## Discussion

Assigning this property a value will set the [`soundName`](soundname.md) and [`url`](url.md) properties to `nil`.

## See Also

### Triggering Alarm Actions

- [`EKAlarmType`](../ekalarmtype.md) — A value that specifies what type of action occurs when the alarm triggers.
- [`type`](type.md) — The type of action to trigger when the alarm fires.
- [`soundName`](soundname.md) — The name of the sound to play when the alarm triggers.
