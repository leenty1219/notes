---
title: "optionAll"
path: /documentation/coregraphics/cgwindowlistoption/optionall
url: https://developer.apple.com/documentation/coregraphics/cgwindowlistoption/optionall
kind: property
module: Core Graphics
platforms: "Mac Catalyst, macOS"
---

# optionAll

*Type Property*

**Availability:** Mac Catalyst, macOS

```swift
static var optionAll: CGWindowListOption { get }
```

## Discussion

List all windows, including both onscreen and offscreen windows. When retrieving a list with this option, the `relativeToWindow` parameter should be set to [`kCGNullWindowID`](../kcgnullwindowid.md).

## See Also

### Type Properties

- [`excludeDesktopElements`](excludedesktopelements.md)
- [`optionIncludingWindow`](optionincludingwindow.md)
- [`optionOnScreenAboveWindow`](optiononscreenabovewindow.md)
- [`optionOnScreenBelowWindow`](optiononscreenbelowwindow.md)
- [`optionOnScreenOnly`](optiononscreenonly.md)
