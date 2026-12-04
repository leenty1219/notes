---
title: "CGRectIntersection(_:_:)"
path: /documentation/coregraphics/cgrectintersection(_:_:)
url: https://developer.apple.com/documentation/coregraphics/cgrectintersection(_:_:)
kind: func
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# CGRectIntersection(_:_:)

*Function*

Returns the intersection of two rectangles.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func CGRectIntersection(_ r1: CGRect, _ r2: CGRect) -> CGRect
```

## Parameters

- `r1`: The first source rectangle.
- `r2`: The second source rectangle.

## Return Value

A rectangle that represents the intersection of the two specified rectangles. If the two rectangles do not intersect, returns the null rectangle. To check for this condition, use [`CGRectIsNull(_:)`](cgrectisnull(__)~928c8e.md).

## Discussion

Both rectangles are standardized prior to calculating the intersection.

## See Also

### Modifying Rectangles

- [`CGRectInset(_:_:_:)`](cgrectinset(______)~3d8da5.md) — Returns a rectangle that is smaller or larger than the source rectangle, with the same center point.
- [`CGRectIntegral(_:)`](cgrectintegral(__)~72a8d8.md) — Returns the smallest rectangle that results from converting the source rectangle values to integers.
- [`CGRectOffset(_:_:_:)`](cgrectoffset(______)~16d963.md) — Returns a rectangle with an origin that is offset from that of the source rectangle.
- [`CGRectStandardize(_:)`](cgrectstandardize(__)~334c14.md) — Returns a rectangle with a positive width and height.
- [`CGRectUnion(_:_:)`](cgrectunion(____)~dfe7cc.md) — Returns the smallest rectangle that contains the two source rectangles.
