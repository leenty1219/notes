---
title: "isActivityFullscreen"
path: /documentation/swiftui/environmentvalues/isactivityfullscreen
url: https://developer.apple.com/documentation/swiftui/environmentvalues/isactivityfullscreen
kind: property
module: SwiftUI
platforms: "iOS 16.1+, iPadOS 16.1+"
---

# isActivityFullscreen

*Instance Property*

A Boolean value that indicates whether the Live Activity appears in a full-screen presentation.

**Availability:** iOS 16.1+, iPadOS 16.1+

```swift
@backDeployed(before: iOS 17.0)
var isActivityFullscreen: Bool { get }
```

## Discussion

When a Live Activity fills the entire screen, the system extends the background tint color you set with the [`activityBackgroundTint(_:)`](../view/activitybackgroundtint(__)~84341a.md) modifier to fill the screen.

Note that this environment variable is always `false` in iOS 16.

## See Also

### Configuring a Live Activity

- [`activitySystemActionForegroundColor(_:)`](../view/activitysystemactionforegroundcolor(__)~ca99eb.md) — The text color for the auxiliary action button that the system shows next to a Live Activity on the Lock Screen.
- [`activityBackgroundTint(_:)`](../view/activitybackgroundtint(__)~84341a.md) — Sets the tint color for the background of a Live Activity that appears on the Lock Screen.
- [`activityFamily`](activityfamily.md) — The size family of the current Live Activity.
