---
title: "appInfo"
path: /documentation/swiftui/commandgroupplacement/appinfo
url: https://developer.apple.com/documentation/swiftui/commandgroupplacement/appinfo
kind: property
module: SwiftUI
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, visionOS 1.0+"
---

# appInfo

*Type Property*

Placement for commands that provide information about the app, the terms of the user’s license agreement, and so on.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, visionOS 1.0+

```swift
static let appInfo: CommandGroupPlacement
```

## Discussion

By default, this group includes the following command in macOS:

- About App

## See Also

### App interactions

- [`appSettings`](appsettings.md) — Placement for commands that expose app settings and preferences.
- [`appTermination`](apptermination.md) — Placement for commands that result in app termination.
- [`appVisibility`](appvisibility.md) — Placement for commands that control the visibility of running apps.
- [`systemServices`](systemservices.md) — Placement for commands that expose services other apps provide.
