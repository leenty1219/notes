---
title: "CGDisplayStreamUpdateRectType.refreshedRects"
path: /documentation/coregraphics/cgdisplaystreamupdaterecttype/refreshedrects
url: https://developer.apple.com/documentation/coregraphics/cgdisplaystreamupdaterecttype/refreshedrects
kind: case
module: Core Graphics
platforms: "Mac Catalyst, macOS"
---

# CGDisplayStreamUpdateRectType.refreshedRects

*Case*

The rectangles for the portions of the display that were redrawn.

**Availability:** Mac Catalyst, macOS

```swift
case refreshedRects
```

## See Also

### Constants

- [`CGDisplayStreamUpdateRectType.movedRects`](movedrects.md) — The rectangles for the portions of the display that were simply moved from one part of the display to another.
- [`CGDisplayStreamUpdateRectType.dirtyRects`](dirtyrects.md) — The union of both rectangles that were redrawn and rectangles that were moved.
- [`CGDisplayStreamUpdateRectType.reducedDirtyRects`](reduceddirtyrects.md) — The union is calculated and then simplified. This reduces the number of rectangles returned to your app, but it may report some pixels that were not actually changed.
