---
title: "optionOnScreenOnly"
path: /documentation/coregraphics/cgwindowlistoption/optiononscreenonly
url: https://developer.apple.com/documentation/coregraphics/cgwindowlistoption/optiononscreenonly
kind: property
module: Core Graphics
platforms: "Mac Catalyst, macOS"
---

# optionOnScreenOnly

*Type Property*

**Availability:** Mac Catalyst, macOS

```swift
static var optionOnScreenOnly: CGWindowListOption { get }
```

## Discussion

List all windows that are currently onscreen. Windows are returned in order from front to back. When retrieving a list with this option, the `relativeToWindow` parameter should be set to [`kCGNullWindowID`](../kcgnullwindowid.md).

## See Also

### Type Properties

- [`excludeDesktopElements`](excludedesktopelements.md)
- [`optionAll`](optionall.md)
- [`optionIncludingWindow`](optionincludingwindow.md)
- [`optionOnScreenAboveWindow`](optiononscreenabovewindow.md)
- [`optionOnScreenBelowWindow`](optiononscreenbelowwindow.md)
