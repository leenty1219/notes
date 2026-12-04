---
title: "excludeDesktopElements"
path: /documentation/coregraphics/cgwindowlistoption/excludedesktopelements
url: https://developer.apple.com/documentation/coregraphics/cgwindowlistoption/excludedesktopelements
kind: property
module: Core Graphics
platforms: "Mac Catalyst, macOS"
---

# excludeDesktopElements

*Type Property*

**Availability:** Mac Catalyst, macOS

```swift
static var excludeDesktopElements: CGWindowListOption { get }
```

## Discussion

Exclude any windows from the list that are elements of the desktop, including the background picture and desktop icons. You may combine this option with the other options.

## See Also

### Type Properties

- [`optionAll`](optionall.md)
- [`optionIncludingWindow`](optionincludingwindow.md)
- [`optionOnScreenAboveWindow`](optiononscreenabovewindow.md)
- [`optionOnScreenBelowWindow`](optiononscreenbelowwindow.md)
- [`optionOnScreenOnly`](optiononscreenonly.md)
