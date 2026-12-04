---
title: "CGRectUnion(_:_:)"
path: /documentation/coregraphics/cgrectunion(_:_:)
url: https://developer.apple.com/documentation/coregraphics/cgrectunion(_:_:)
kind: func
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# CGRectUnion(_:_:)

*Function*

Returns the smallest rectangle that contains the two source rectangles.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func CGRectUnion(_ r1: CGRect, _ r2: CGRect) -> CGRect
```

## Parameters

- `r1`: The first source rectangle.
- `r2`: The second source rectangle.

## Return Value

The smallest rectangle that completely contains both of the source rectangles.

## Discussion

Both rectangles are standardized prior to calculating the union. If either of the rectangles is a null rectangle, a copy of the other rectangle is returned (resulting in a null rectangle if both rectangles are null). Otherwise a rectangle that completely contains the source rectangles is returned.

## See Also

### Modifying Rectangles

- [`CGRectInset(_:_:_:)`](cgrectinset(______)~3d8da5.md) — Returns a rectangle that is smaller or larger than the source rectangle, with the same center point.
- [`CGRectIntegral(_:)`](cgrectintegral(__)~72a8d8.md) — Returns the smallest rectangle that results from converting the source rectangle values to integers.
- [`CGRectIntersection(_:_:)`](cgrectintersection(____)~5a8eb6.md) — Returns the intersection of two rectangles.
- [`CGRectOffset(_:_:_:)`](cgrectoffset(______)~16d963.md) — Returns a rectangle with an origin that is offset from that of the source rectangle.
- [`CGRectStandardize(_:)`](cgrectstandardize(__)~334c14.md) — Returns a rectangle with a positive width and height.
