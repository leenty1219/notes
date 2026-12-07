---
title: "optionOnScreenAboveWindow"
path: /documentation/coregraphics/cgwindowlistoption/optiononscreenabovewindow
url: https://developer.apple.com/documentation/coregraphics/cgwindowlistoption/optiononscreenabovewindow
kind: property
module: Core Graphics
platforms: "Mac Catalyst, macOS"
---

# optionOnScreenAboveWindow

*Type Property*

**Availability:** Mac Catalyst, macOS

```swift
static var optionOnScreenAboveWindow: CGWindowListOption { get }
```

## Discussion

List all windows that are currently onscreen and in front of the window specified in the `relativeToWindow` parameter. Windows are returned in order from front to back.

## See Also

### Type Properties

- [`excludeDesktopElements`](excludedesktopelements.md)
- [`optionAll`](optionall.md)
- [`optionIncludingWindow`](optionincludingwindow.md)
- [`optionOnScreenBelowWindow`](optiononscreenbelowwindow.md)
- [`optionOnScreenOnly`](optiononscreenonly.md)
