---
title: "reducedDirtyRectangleCount"
path: /documentation/coregraphics/cgscreenupdateoperation/reduceddirtyrectanglecount
url: https://developer.apple.com/documentation/coregraphics/cgscreenupdateoperation/reduceddirtyrectanglecount
kind: property
module: Core Graphics
platforms: "Mac Catalyst, macOS"
---

# reducedDirtyRectangleCount

*Type Property*

**Availability:** Mac Catalyst, macOS

```swift
static var reducedDirtyRectangleCount: CGScreenUpdateOperation { get }
```

## Discussion

When presented as part of the requested operations to the function [`CGWaitForScreenUpdateRects(_:_:_:_:_:)`](../cgwaitforscreenupdaterects(__________)~b8c02a.md), specifies that the function should try to minimize the number of rectangles returned to represent the changed areas of the display.  The function may combine adjacent rectangles within a larger bounding rectangle, which may include unmodified areas of the display.

## See Also

### Constants

- [`refresh`](refresh.md) — A screen-refresh operation.
- [`move`](move.md) — A screen-move operation.
