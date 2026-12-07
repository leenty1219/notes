---
title: "appVisibility"
path: /documentation/swiftui/commandgroupplacement/appvisibility
url: https://developer.apple.com/documentation/swiftui/commandgroupplacement/appvisibility
kind: property
module: SwiftUI
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, visionOS 1.0+"
---

# appVisibility

*Type Property*

Placement for commands that control the visibility of running apps.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, visionOS 1.0+

```swift
static let appVisibility: CommandGroupPlacement
```

## Discussion

By default, this group includes the following commands in macOS:

- Hide App
- Hide Others
- Show All

## See Also

### App interactions

- [`appInfo`](appinfo.md) — Placement for commands that provide information about the app, the terms of the user’s license agreement, and so on.
- [`appSettings`](appsettings.md) — Placement for commands that expose app settings and preferences.
- [`appTermination`](apptermination.md) — Placement for commands that result in app termination.
- [`systemServices`](systemservices.md) — Placement for commands that expose services other apps provide.
