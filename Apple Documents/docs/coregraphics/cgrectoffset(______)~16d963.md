---
title: "CGRectOffset(_:_:_:)"
path: /documentation/coregraphics/cgrectoffset(_:_:_:)
url: https://developer.apple.com/documentation/coregraphics/cgrectoffset(_:_:_:)
kind: func
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# CGRectOffset(_:_:_:)

*Function*

Returns a rectangle with an origin that is offset from that of the source rectangle.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func CGRectOffset(_ rect: CGRect, _ dx: CGFloat, _ dy: CGFloat) -> CGRect
```

## Parameters

- `rect`: The source rectangle.
- `dx`: The offset value for the x-coordinate.
- `dy`: The offset value for the  y-coordinate.

## Return Value

A rectangle that is the same size as the source, but with its origin offset by `dx` units along the x-axis and `dy` units along the y-axis with respect to the source. Returns a null rectangle if `rect` is a null rectangle.

## See Also

### Modifying Rectangles

- [`CGRectInset(_:_:_:)`](cgrectinset(______)~3d8da5.md) — Returns a rectangle that is smaller or larger than the source rectangle, with the same center point.
- [`CGRectIntegral(_:)`](cgrectintegral(__)~72a8d8.md) — Returns the smallest rectangle that results from converting the source rectangle values to integers.
- [`CGRectIntersection(_:_:)`](cgrectintersection(____)~5a8eb6.md) — Returns the intersection of two rectangles.
- [`CGRectStandardize(_:)`](cgrectstandardize(__)~334c14.md) — Returns a rectangle with a positive width and height.
- [`CGRectUnion(_:_:)`](cgrectunion(____)~dfe7cc.md) — Returns the smallest rectangle that contains the two source rectangles.
