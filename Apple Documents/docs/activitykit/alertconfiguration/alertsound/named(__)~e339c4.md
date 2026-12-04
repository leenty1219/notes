---
title: "named(_:)"
path: /documentation/activitykit/alertconfiguration/alertsound/named(_:)
url: https://developer.apple.com/documentation/activitykit/alertconfiguration/alertsound/named(_:)
kind: method
module: ActivityKit
platforms: "iOS 16.1+, iPadOS 16.1+"
---

# named(_:)

*Type Method*

A function you use to configure a custom sound for a Live Activity update alert.

**Availability:** iOS 16.1+, iPadOS 16.1+

```swift
static func named(_ name: String) -> AlertConfiguration.AlertSound
```

## Parameters

- `name`: The name of the sound file to use for the alert. Choose a file that’s in your app’s main bundle or the `Library/Sounds` folder of your app’s data container.

## See Also

### Configuring the alert sound

- [`default`](default.md) — A value that represents the system’s default alert sound.
