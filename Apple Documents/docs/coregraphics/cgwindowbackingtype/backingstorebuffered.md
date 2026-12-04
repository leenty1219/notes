---
title: "CGWindowBackingType.backingStoreBuffered"
path: /documentation/coregraphics/cgwindowbackingtype/backingstorebuffered
url: https://developer.apple.com/documentation/coregraphics/cgwindowbackingtype/backingstorebuffered
kind: case
module: Core Graphics
platforms: "Mac Catalyst, macOS"
---

# CGWindowBackingType.backingStoreBuffered

*Case*

**Availability:** Mac Catalyst, macOS

```swift
case backingStoreBuffered
```

## Discussion

The window draws into a display buffer and then flushes that buffer to the screen.

You should typically use this mode. It supports hardware acceleration, Quartz drawing, and takes advantage of the GPU when possible. It also supports alpha channel drawing, opacity controls, using the compositor.

## See Also

### Constants

- [`CGWindowBackingType.backingStoreNonretained`](backingstorenonretained.md)
- [`CGWindowBackingType.backingStoreRetained`](backingstoreretained.md)
