---
title: "AlertConfiguration.AlertSound"
path: /documentation/activitykit/alertconfiguration/alertsound
url: https://developer.apple.com/documentation/activitykit/alertconfiguration/alertsound
kind: struct
module: ActivityKit
platforms: "iOS 16.1+, iPadOS 16.1+"
---

# AlertConfiguration.AlertSound

*Structure*

An object that describes the sound to play for a Live Activity update alert.

**Availability:** iOS 16.1+, iPadOS 16.1+

```swift
struct AlertSound
```

## Topics

### Configuring the alert sound

- [`named(_:)`](alertsound/named(__)~e339c4.md) — A function you use to configure a custom sound for a Live Activity update alert.
- [`default`](alertsound/default.md) — A value that represents the system’s default alert sound.

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Configuring Live Activity alerts

- [`init(title:body:sound:)`](init(title_body_sound_)~22bf7a.md) — Initializes a new alert configuration for a Live Activity update.
- [`title`](title.md) — A short title that describes the purpose of the Live Activity update on Apple Watch.
- [`body`](body.md) — The main text that appears on the alert for a Live Activity update on Apple Watch.
- [`sound`](sound.md) — The sound the system plays when the Live Activity alert appears on a person’s device.
