---
title: "CGPathCreateCopyByStrokingPath"
path: /documentation/coregraphics/cgpathcreatecopybystrokingpath
url: https://developer.apple.com/documentation/coregraphics/cgpathcreatecopybystrokingpath
kind: func
module: Core Graphics
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# CGPathCreateCopyByStrokingPath

*Function*

Creates a stroked copy of another path.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+, watchOS 2.0+

```occ
extern CGPathRefCGPathCreateCopyByStrokingPath(CGPathRef path, const CGAffineTransform *transform, CGFloat lineWidth, CGLineCap lineCap, CGLineJoin lineJoin, CGFloat miterLimit);
```

## Parameters

- `path`: The path to copy.
- `transform`: A pointer to an affine transformation matrix, or `NULL` if no transformation is needed. If specified, Core Graphics applies the transformation to elements of the converted path before adding them to the new path.
- `lineWidth`: The line width to use, in user space units. The value must be greater than `0`.
- `lineCap`: A line cap style constant—[`CGLineCap.butt`](cglinecap/butt.md) (the default), [`CGLineCap.round`](cglinecap/round.md), or [`CGLineCap.square`](cglinecap/square.md).
- `lineJoin`: A line join value—[`CGLineJoin.miter`](cglinejoin/miter.md) (the default), [`CGLineJoin.round`](cglinejoin/round.md), or [`CGLineJoin.bevel`](cglinejoin/bevel.md).
- `miterLimit`: The miter limit to use.

## Return Value

A new, immutable path. You are responsible for releasing this object.

## Discussion

The new path is created so that filling the new path draws the same pixels as stroking the original path.

If the line join style is set to `kCGLineJoinMiter`, Core Graphics uses the miter limit to determine whether the lines should be joined with a bevel instead of a miter. Core Graphics divides the length of the miter by the line width. If the result is greater than the miter limit, Core Graphics converts the style to a bevel.

## See Also

### Copying a Graphics Path

- [`copy()`](cgpath/copy().md) — Creates an immutable copy of a graphics path.
- [`copy(using:)`](cgpath/copy(using_)~2fbdc4.md) — Creates an immutable copy of a graphics path transformed by a transformation matrix.
- [`CGPathCreateCopyByDashingPath`](cgpathcreatecopybydashingpath.md) — Creates a dashed copy of another path.
- [`mutableCopy()`](cgpath/mutablecopy().md) — Creates a mutable copy of an existing graphics path.
- [`mutableCopy(using:)`](cgpath/mutablecopy(using_)~f43718.md) — Creates a mutable copy of a graphics path transformed by a transformation matrix.
