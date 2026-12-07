---
title: "optionOnScreenBelowWindow"
path: /documentation/coregraphics/cgwindowlistoption/optiononscreenbelowwindow
url: https://developer.apple.com/documentation/coregraphics/cgwindowlistoption/optiononscreenbelowwindow
kind: property
module: Core Graphics
platforms: "Mac Catalyst, macOS"
---

# optionOnScreenBelowWindow

*Type Property*

**Availability:** Mac Catalyst, macOS

```swift
static var optionOnScreenBelowWindow: CGWindowListOption { get }
```

## Discussion

List all windows that are currently onscreen and in behind the window specified in the `relativeToWindow` parameter. Windows are returned in order from front to back.

## See Also

### Type Properties

- [`excludeDesktopElements`](excludedesktopelements.md)
- [`optionAll`](optionall.md)
- [`optionIncludingWindow`](optionincludingwindow.md)
- [`optionOnScreenAboveWindow`](optiononscreenabovewindow.md)
- [`optionOnScreenOnly`](optiononscreenonly.md)
