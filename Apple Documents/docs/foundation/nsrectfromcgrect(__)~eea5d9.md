---
title: "NSRectFromCGRect(_:)"
path: /documentation/foundation/nsrectfromcgrect(_:)
url: https://developer.apple.com/documentation/foundation/nsrectfromcgrect(_:)
kind: func
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# NSRectFromCGRect(_:)

*Function*

Returns an `NSRect` typecast from a `CGRect`.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func NSRectFromCGRect(_ cgrect: CGRect) -> NSRect
```

## Return Value

An `NSRect` typecast from a `CGRect`.

## See Also

### Related Documentation

- [`NSPointFromCGPoint(_:)`](nspointfromcgpoint(__)~24e6d2.md) — Returns an `NSPoint` typecast from a `CGPoint`.
- [`NSSizeFromCGSize(_:)`](nssizefromcgsize(__)~08dade.md) — Returns an `NSSize` typecast from a `CGSize`.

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
