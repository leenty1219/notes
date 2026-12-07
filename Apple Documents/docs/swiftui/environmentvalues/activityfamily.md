---
title: "activityFamily"
path: /documentation/swiftui/environmentvalues/activityfamily
url: https://developer.apple.com/documentation/swiftui/environmentvalues/activityfamily
kind: property
module: SwiftUI
platforms: "iOS 18.0+, iPadOS 18.0+"
---

# activityFamily

*Instance Property*

The size family of the current Live Activity.

**Availability:** iOS 18.0+, iPadOS 18.0+

```swift
var activityFamily: ActivityFamily { get set }
```

## Discussion

A Live Activity you initiate on one device can also appear on a remote device that renders the Live Activity in a different family size. As a result, it renders for a specific family, depending on both the device and the location in which it appears. For example, when rendering on the iOS or iPadOS Lock Screen, the current family is doc://com.apple.comdumentation/documentation/WidgetKit/ActivityFamily/medium.

Use [`supplementalActivityFamilies(_:)`](../widgetconfiguration/supplementalactivityfamilies(__)~b2c5cd.md) to opt in and allow your Live Activity to render with additional families.

## See Also

### Configuring a Live Activity

- [`activitySystemActionForegroundColor(_:)`](../view/activitysystemactionforegroundcolor(__)~ca99eb.md) — The text color for the auxiliary action button that the system shows next to a Live Activity on the Lock Screen.
- [`activityBackgroundTint(_:)`](../view/activitybackgroundtint(__)~84341a.md) — Sets the tint color for the background of a Live Activity that appears on the Lock Screen.
- [`isActivityFullscreen`](isactivityfullscreen.md) — A Boolean value that indicates whether the Live Activity appears in a full-screen presentation.
