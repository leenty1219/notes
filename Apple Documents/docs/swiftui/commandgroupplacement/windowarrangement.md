---
title: "windowArrangement"
path: /documentation/swiftui/commandgroupplacement/windowarrangement
url: https://developer.apple.com/documentation/swiftui/commandgroupplacement/windowarrangement
kind: property
module: SwiftUI
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, visionOS 1.0+"
---

# windowArrangement

*Type Property*

Placement for commands that arrange all of an app’s windows.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, visionOS 1.0+

```swift
static let windowArrangement: CommandGroupPlacement
```

## Discussion

By default, this group includes the following command in macOS:

- Bring All to Front

## See Also

### Windows

- [`singleWindowList`](singlewindowlist.md) — Placement for commands that describe and reveal any windows that the app defines.
- [`windowList`](windowlist.md) — Placement for commands that describe and reveal the app’s open windows.
- [`windowSize`](windowsize.md) — Placement for commands that control the size of the window.
