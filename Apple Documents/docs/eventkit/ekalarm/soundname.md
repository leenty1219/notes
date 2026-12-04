---
title: "soundName"
path: /documentation/eventkit/ekalarm/soundname
url: https://developer.apple.com/documentation/eventkit/ekalarm/soundname
kind: property
module: EventKit
platforms: "macOS 10.8+"
---

# soundName

*Instance Property*

The name of the sound to play when the alarm triggers.

**Availability:** macOS 10.8+

```swift
var soundName: String? { get set }
```

## Mentioned in

- [Setting an alarm](../setting-an-alarm.md)

## Discussion

The value of this property is the name of a system sound that can be used with the [`init(named:)`](../../appkit/nssound/init(named_)~8e2b57.md) class method to create an `NSSound` object. Assigning this property a value will set the [`emailAddress`](emailaddress.md) and [`url`](url.md) properties to `nil`.

## See Also

### Triggering Alarm Actions

- [`EKAlarmType`](../ekalarmtype.md) — A value that specifies what type of action occurs when the alarm triggers.
- [`type`](type.md) — The type of action to trigger when the alarm fires.
- [`emailAddress`](emailaddress.md) — The recipient of an email to send when the alarm triggers.
