---
title: "NSRect"
path: /documentation/foundation/nsrect
url: https://developer.apple.com/documentation/foundation/nsrect
kind: typealias
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# NSRect

*Type Alias*

A rectangle.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
typealias NSRect = CGRect
```

## Discussion

When building for 64 bit systems, or building 32 bit like 64 bit, `NSRect` is typedef’d to `CGRect`.

## Topics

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
- [`NSMinX(_:)`](nsminx(__)~289b2c.md) — Returns the smallest x coordinate of a given rectangle.
- [`NSMinY(_:)`](nsminy(__)~8d0c37.md) — Returns the smallest y coordinate of a given rectangle.
- [`NSMouseInRect(_:_:_:)`](nsmouseinrect(______)~9a61e6.md) — Returns a Boolean value that indicates whether the point is in the specified rectangle.
- [`NSOffsetRect(_:_:_:)`](nsoffsetrect(______)~1232ab.md) — Offsets the rectangle by the specified amount.
- [`NSPointInRect(_:_:)`](nspointinrect(____)~7c87fe.md) — Returns a Boolean value that indicates whether a given point is in a given rectangle.
- [`NSRectFromString(_:)`](nsrectfromstring(__)~3ae493.md) — Returns a rectangle from a text-based representation.
- [`NSStringFromRect(_:)`](nsstringfromrect(__)~6d79d8.md) — Returns a string representation of a rectangle.
- [`NSRectFromCGRect(_:)`](nsrectfromcgrect(__)~eea5d9.md) — Returns an `NSRect` typecast from a `CGRect`.
- [`NSRectToCGRect(_:)`](nsrecttocgrect(__)~b5cfa2.md) — Returns a `CGRect` typecast from an `NSRect`.
- [`NSUnionRect(_:_:)`](nsunionrect(____)~ceedb8.md) — Calculates the union of two rectangles.
- [`NSWidth(_:)`](nswidth(__)~454afc.md) — Returns the width of the specified rectangle.

### Zero Constant

- [`NSZeroRect`](nszerorect.md) — An `NSRect` structure set to `0` in width and height.

### Related Types

- [`NSRectEdge`](nsrectedge.md)
- [`AlignmentOptions`](alignmentoptions.md) — Values representing alignment operations.
- [`NSRectArray`](nsrectarray.md) — Type indicating a parameter is array of `NSRect` structures.
- [`NSRectPointer`](nsrectpointer.md) — Type indicating a parameter is a pointer to an `NSRect` structure.

## See Also

### Geometry

- [`CGFloat`](../corefoundation/cgfloat-swift.struct.md) — The basic type for floating-point scalar values in Core Graphics and related frameworks.
- [`NSPoint`](nspoint.md) — A point in a Cartesian coordinate system.
- [`NSSize`](nssize.md) — A two-dimensional size.
- [`AffineTransform`](affinetransform.md) — A graphics coordinate transformation.
- [`NSEdgeInsets`](nsedgeinsets.md) — A description of the distance between the edges of two rectangles.
