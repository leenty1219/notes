---
title: "appSettings"
path: /documentation/swiftui/commandgroupplacement/appsettings
url: https://developer.apple.com/documentation/swiftui/commandgroupplacement/appsettings
kind: property
module: SwiftUI
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, visionOS 1.0+"
---

# appSettings

*Type Property*

Placement for commands that expose app settings and preferences.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, visionOS 1.0+

```swift
static let appSettings: CommandGroupPlacement
```

## Discussion

By default, this group includes the following command in macOS:

- Preferences

## See Also

### App interactions

- [`appInfo`](appinfo.md) — Placement for commands that provide information about the app, the terms of the user’s license agreement, and so on.
- [`appTermination`](apptermination.md) — Placement for commands that result in app termination.
- [`appVisibility`](appvisibility.md) — Placement for commands that control the visibility of running apps.
- [`systemServices`](systemservices.md) — Placement for commands that expose services other apps provide.
