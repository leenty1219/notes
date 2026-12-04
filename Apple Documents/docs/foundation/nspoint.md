---
title: "NSPoint"
path: /documentation/foundation/nspoint
url: https://developer.apple.com/documentation/foundation/nspoint
kind: typealias
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# NSPoint

*Type Alias*

A point in a Cartesian coordinate system.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
typealias NSPoint = CGPoint
```

## Discussion

Prior to OS X v10.5 the coordinates were represented by `float` values rather than `CGFloat` values.

When building for 64 bit systems, or building 32 bit like 64 bit, `NSPoint` is typedef’d to `CGPoint`.

## Topics

### Managing Points

- [`NSEqualPoints(_:_:)`](nsequalpoints(____)~30093c.md) — Returns a Boolean value that indicates whether two points are equal.
- [`NSMakePoint(_:_:)`](nsmakepoint(____)~94f043.md) — Creates a new `NSPoint` from the specified values.
- [`NSPointFromString(_:)`](nspointfromstring(__)~fe439e.md) — Returns a point from a text-based representation.
- [`NSStringFromPoint(_:)`](nsstringfrompoint(__)~fc59f7.md) — Returns a string representation of a point.
- [`NSPointFromCGPoint(_:)`](nspointfromcgpoint(__)~24e6d2.md) — Returns an `NSPoint` typecast from a `CGPoint`.
- [`NSPointToCGPoint(_:)`](nspointtocgpoint(__)~7152ba.md) — Returns a `CGPoint` typecast from an `NSPoint`.

### Zero Constant

- [`NSZeroPoint`](nszeropoint.md) — An `NSPoint` structure with both x and y coordinates set to `0`.

### Related Types

- [`NSPointArray`](nspointarray.md) — Type indicating a parameter is array of `NSPoint` structures.
- [`NSPointPointer`](nspointpointer.md) — Type indicating a parameter is a pointer to an `NSPoint` structure.

## See Also

### Geometry

- [`CGFloat`](../corefoundation/cgfloat-swift.struct.md) — The basic type for floating-point scalar values in Core Graphics and related frameworks.
- [`NSSize`](nssize.md) — A two-dimensional size.
- [`NSRect`](nsrect.md) — A rectangle.
- [`AffineTransform`](affinetransform.md) — A graphics coordinate transformation.
- [`NSEdgeInsets`](nsedgeinsets.md) — A description of the distance between the edges of two rectangles.
