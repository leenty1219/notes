---
title: "CGDisplayStreamUpdateRectType.movedRects"
path: /documentation/coregraphics/cgdisplaystreamupdaterecttype/movedrects
url: https://developer.apple.com/documentation/coregraphics/cgdisplaystreamupdaterecttype/movedrects
kind: case
module: Core Graphics
platforms: "Mac Catalyst, macOS"
---

# CGDisplayStreamUpdateRectType.movedRects

*Case*

The rectangles for the portions of the display that were simply moved from one part of the display to another.

**Availability:** Mac Catalyst, macOS

```swift
case movedRects
```

## See Also

### Constants

- [`CGDisplayStreamUpdateRectType.refreshedRects`](refreshedrects.md) — The rectangles for the portions of the display that were redrawn.
- [`CGDisplayStreamUpdateRectType.dirtyRects`](dirtyrects.md) — The union of both rectangles that were redrawn and rectangles that were moved.
- [`CGDisplayStreamUpdateRectType.reducedDirtyRects`](reduceddirtyrects.md) — The union is calculated and then simplified. This reduces the number of rectangles returned to your app, but it may report some pixels that were not actually changed.
