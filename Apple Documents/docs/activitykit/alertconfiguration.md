---
title: "AlertConfiguration"
path: /documentation/activitykit/alertconfiguration
url: https://developer.apple.com/documentation/activitykit/alertconfiguration
kind: struct
module: ActivityKit
platforms: "iOS 16.1+, iPadOS 16.1+"
---

# AlertConfiguration

*Structure*

A structure you use to configure an alert that appears when you update your Live Activity.

**Availability:** iOS 16.1+, iPadOS 16.1+

```swift
struct AlertConfiguration
```

## Mentioned in

- [Displaying live data with Live Activities](displaying-live-data-with-live-activities.md)

## Topics

### Configuring Live Activity alerts

- [`init(title:body:sound:)`](alertconfiguration/init(title_body_sound_)~22bf7a.md) — Initializes a new alert configuration for a Live Activity update.
- [`title`](alertconfiguration/title.md) — A short title that describes the purpose of the Live Activity update on Apple Watch.
- [`body`](alertconfiguration/body.md) — The main text that appears on the alert for a Live Activity update on Apple Watch.
- [`sound`](alertconfiguration/sound.md) — The sound the system plays when the Live Activity alert appears on a person’s device.
- [`AlertConfiguration.AlertSound`](alertconfiguration/alertsound.md) — An object that describes the sound to play for a Live Activity update alert.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Updating a Live Activity

- [`update(_:)`](activity/update(__)~30a533.md) — Updates the dynamic content of the Live Activity.
- [`update(_:alertConfiguration:)`](activity/update(__alertconfiguration_)~fe1e45.md) — Updates the dynamic content of a Live Activity and alerts a person about the Live Activity update.
- [`update(_:alertConfiguration:timestamp:)`](activity/update(__alertconfiguration_timestamp_)~918472.md) — Updates the dynamic content of a Live Activity and alerts a person about the Live Activity update.
