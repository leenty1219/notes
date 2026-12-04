---
title: "title"
path: /documentation/activitykit/alertconfiguration/title
url: https://developer.apple.com/documentation/activitykit/alertconfiguration/title
kind: property
module: ActivityKit
platforms: "iOS 16.1+, iPadOS 16.1+"
---

# title

*Instance Property*

A short title that describes the purpose of the Live Activity update on Apple Watch.

**Availability:** iOS 16.1+, iPadOS 16.1+

```swift
var title: LocalizedStringResource
```

## Discussion

Apple Watch displays this string briefly as part of the alert that appears when you update a Live Activity and choose to alert people about the update. Choose text that’s easy to read at a glance. For example, a pizza delivery app could use “On the way.”

## See Also

### Configuring Live Activity alerts

- [`init(title:body:sound:)`](init(title_body_sound_)~22bf7a.md) — Initializes a new alert configuration for a Live Activity update.
- [`body`](body.md) — The main text that appears on the alert for a Live Activity update on Apple Watch.
- [`sound`](sound.md) — The sound the system plays when the Live Activity alert appears on a person’s device.
- [`AlertConfiguration.AlertSound`](alertsound.md) — An object that describes the sound to play for a Live Activity update alert.
