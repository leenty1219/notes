---
title: "optionIncludingWindow"
path: /documentation/coregraphics/cgwindowlistoption/optionincludingwindow
url: https://developer.apple.com/documentation/coregraphics/cgwindowlistoption/optionincludingwindow
kind: property
module: Core Graphics
platforms: "Mac Catalyst, macOS"
---

# optionIncludingWindow

*Type Property*

**Availability:** Mac Catalyst, macOS

```swift
static var optionIncludingWindow: CGWindowListOption { get }
```

## Discussion

Include the specified window (from the `relativeToWindow` parameter) in the returned list. You must combine this option with the [`optionOnScreenAboveWindow`](optiononscreenabovewindow.md) or [`optionOnScreenBelowWindow`](optiononscreenbelowwindow.md) option to retrieve meaningful results.

## See Also

### Type Properties

- [`excludeDesktopElements`](excludedesktopelements.md)
- [`optionAll`](optionall.md)
- [`optionOnScreenAboveWindow`](optiononscreenabovewindow.md)
- [`optionOnScreenBelowWindow`](optiononscreenbelowwindow.md)
- [`optionOnScreenOnly`](optiononscreenonly.md)
