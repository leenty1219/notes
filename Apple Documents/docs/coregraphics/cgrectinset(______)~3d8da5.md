---
title: "CGRectInset(_:_:_:)"
path: /documentation/coregraphics/cgrectinset(_:_:_:)
url: https://developer.apple.com/documentation/coregraphics/cgrectinset(_:_:_:)
kind: func
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# CGRectInset(_:_:_:)

*Function*

Returns a rectangle that is smaller or larger than the source rectangle, with the same center point.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func CGRectInset(_ rect: CGRect, _ dx: CGFloat, _ dy: CGFloat) -> CGRect
```

## Parameters

- `rect`: The source [`CGRect`](../corefoundation/cgrect.md) structure.
- `dx`: The x-coordinate value to use for adjusting the source rectangle. To create an inset rectangle, specify a positive value. To create a larger, encompassing rectangle, specify a negative value.
- `dy`: The y-coordinate value to use for adjusting the source rectangle. To create an inset rectangle, specify a positive value. To create a larger, encompassing rectangle, specify a negative value.

## Return Value

A rectangle. The origin value is offset in the x-axis by the distance specified by the `dx` parameter and in the y-axis by the distance specified by the `dy` parameter, and its size adjusted by `(2*dx,2*dy)`, relative to the source rectangle. If `dx` and `dy` are positive values, then the rectangle’s size is decreased. If `dx` and `dy` are negative values, the rectangle’s size is increased.

## Discussion

The rectangle is standardized and then the inset parameters are applied. If the resulting rectangle would have a negative height or width, a null rectangle is returned.

## See Also

### Modifying Rectangles

- [`CGRectIntegral(_:)`](cgrectintegral(__)~72a8d8.md) — Returns the smallest rectangle that results from converting the source rectangle values to integers.
- [`CGRectIntersection(_:_:)`](cgrectintersection(____)~5a8eb6.md) — Returns the intersection of two rectangles.
- [`CGRectOffset(_:_:_:)`](cgrectoffset(______)~16d963.md) — Returns a rectangle with an origin that is offset from that of the source rectangle.
- [`CGRectStandardize(_:)`](cgrectstandardize(__)~334c14.md) — Returns a rectangle with a positive width and height.
- [`CGRectUnion(_:_:)`](cgrectunion(____)~dfe7cc.md) — Returns the smallest rectangle that contains the two source rectangles.
