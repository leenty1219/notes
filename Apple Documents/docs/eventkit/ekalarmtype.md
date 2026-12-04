---
title: "EKAlarmType"
path: /documentation/eventkit/ekalarmtype
url: https://developer.apple.com/documentation/eventkit/ekalarmtype
kind: enum
module: EventKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS"
---

# EKAlarmType

*Enumeration*

A value that specifies what type of action occurs when the alarm triggers.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS

```swift
enum EKAlarmType
```

## Topics

### Constants

- [`EKAlarmType.display`](ekalarmtype/display.md) — The alarm displays a message.
- [`EKAlarmType.audio`](ekalarmtype/audio.md) — The alarm plays a sound.
- [`EKAlarmType.procedure`](ekalarmtype/procedure.md) — The alarm opens a URL.
- [`EKAlarmType.email`](ekalarmtype/email.md) — The alarm sends an email.

### Initializers

- [`init(rawValue:)`](ekalarmtype/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Triggering Alarm Actions

- [`type`](ekalarm/type.md) — The type of action to trigger when the alarm fires.
- [`emailAddress`](ekalarm/emailaddress.md) — The recipient of an email to send when the alarm triggers.
- [`soundName`](ekalarm/soundname.md) — The name of the sound to play when the alarm triggers.
