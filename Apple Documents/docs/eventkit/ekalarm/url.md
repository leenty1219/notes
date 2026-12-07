---
title: "url"
path: /documentation/eventkit/ekalarm/url
url: https://developer.apple.com/documentation/eventkit/ekalarm/url
kind: property
module: EventKit
platforms: "macOS 10.8+ (deprecated 10.9)"
---

# url

*Instance Property*

The URL to open when the alarm triggers.

**Availability:** macOS 10.8+ (deprecated 10.9)

```occ
@property (nonatomic, copy, nullable) NSURL * url;
```

## Mentioned in

- [Setting an alarm](../setting-an-alarm.md)

## Discussion

Assigning this property a value will set the [`emailAddress`](emailaddress.md) and [`soundName`](soundname.md) properties to `nil`.

## See Also

### Triggering Alarm Actions

- [`EKAlarmType`](../ekalarmtype.md) — A value that specifies what type of action occurs when the alarm triggers.
- [`type`](type.md) — The type of action to trigger when the alarm fires.
- [`emailAddress`](emailaddress.md) — The recipient of an email to send when the alarm triggers.
- [`soundName`](soundname.md) — The name of the sound to play when the alarm triggers.
