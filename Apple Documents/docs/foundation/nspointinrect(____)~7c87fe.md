---
title: "NSPointInRect(_:_:)"
path: /documentation/foundation/nspointinrect(_:_:)
url: https://developer.apple.com/documentation/foundation/nspointinrect(_:_:)
kind: func
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# NSPointInRect(_:_:)

*Function*

Returns a Boolean value that indicates whether a given point is in a given rectangle.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func NSPointInRect(_ aPoint: NSPoint, _ aRect: NSRect) -> Bool
```

## Return Value

[`true`](../swift/true.md) if `aPoint` is located within the rectangle represented by `aRect`, otherwise [`false`](../swift/false.md).

## Discussion

Point-in-rectangle functions generally assume that the “upper” and “left” edges of a rectangle are inside  the rectangle boundaries, while the “lower” and “right” edges are outside the boundaries. This method treats the “upper” and “left” edges of the rectangle as the ones containing the origin of the rectangle.

### Special Considerations

The meanings of “upper” and “lower” (and “left” and “right”) are relative to the current coordinate system and the location of the rectangle. For a rectangle of positive height located in positive x and y coordinates:

- In the default macOS desktop coordinate system—where the origin is at the bottom left—the rectangle edge closest to the bottom of the screen is the “upper” edge (and is considered inside the rectangle).
- On iOS and in a flipped coordinate system in macOS desktop—where the origin is at the top left—the rectangle edge closest to the bottom of the screen is the “lower” edge (and is considered outside the rectangle).

## See Also

### Managing Rectangles

- [`NSContainsRect(_:_:)`](nscontainsrect(____)~274f27.md) — Returns a Boolean value that indicates whether one rectangle completely encloses another.
- [`NSDivideRect(_:_:_:_:_:)`](nsdividerect(__________)~c2d436.md) — Divides a rectangle into two new rectangles.
- [`NSEqualRects(_:_:)`](nsequalrects(____)~c81295.md) — Returns a Boolean value that indicates whether the two rectangles are equal.
- [`NSIsEmptyRect(_:)`](nsisemptyrect(__)~baa05f.md) — Returns a Boolean value that indicates whether a given rectangle is empty.
- [`NSHeight(_:)`](nsheight(__)~c69227.md) — Returns the height of a given rectangle.
- [`NSInsetRect(_:_:_:)`](nsinsetrect(______)~7df887.md) — Insets a rectangle by a specified amount.
- [`NSIntegralRect(_:)`](nsintegralrect(__)~7d3c45.md) — Adjusts the sides of a rectangle to integer values.
- [`NSIntegralRectWithOptions(_:_:)`](nsintegralrectwithoptions(____)~e82be8.md) — Adjusts the sides of a rectangle to integral values using the specified options.
- [`NSIntersectionRect(_:_:)`](nsintersectionrect(____)~b0a1ac.md) — Calculates the intersection of two rectangles.
- [`NSIntersectsRect(_:_:)`](nsintersectsrect(____)~5d400f.md) — Returns a Boolean value that indicates whether two rectangles intersect.
- [`NSMakeRect(_:_:_:_:)`](nsmakerect(________)~f5beac.md) — Creates a new `NSRect` from the specified values.
- [`NSMaxX(_:)`](nsmaxx(__)~f42977.md) — Returns the largest x coordinate of a given rectangle.
- [`NSMaxY(_:)`](nsmaxy(__)~37ef16.md) — Returns the largest y coordinate of a given rectangle.
- [`NSMidX(_:)`](nsmidx(__)~a6b77d.md) — Returns the x coordinate of a given rectangle’s midpoint.
- [`NSMidY(_:)`](nsmidy(__)~dbb528.md) — Returns the y coordinate of a given rectangle’s midpoint.
