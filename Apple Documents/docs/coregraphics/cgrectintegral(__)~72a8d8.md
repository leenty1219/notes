---
title: "CGRectIntegral(_:)"
path: /documentation/coregraphics/cgrectintegral(_:)
url: https://developer.apple.com/documentation/coregraphics/cgrectintegral(_:)
kind: func
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# CGRectIntegral(_:)

*Function*

Returns the smallest rectangle that results from converting the source rectangle values to integers.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func CGRectIntegral(_ rect: CGRect) -> CGRect
```

## Parameters

- `rect`: The source rectangle.

## Return Value

A rectangle with the smallest integer values for its origin and size that contains the source rectangle. That is, given a rectangle with fractional origin or size values, `CGRectIntegral` rounds the rectangle’s origin downward and its size upward to the nearest whole integers, such that the result contains the original rectangle. Returns a null rectangle if `rect` is a null rectangle.

## See Also

### Modifying Rectangles

- [`CGRectInset(_:_:_:)`](cgrectinset(______)~3d8da5.md) — Returns a rectangle that is smaller or larger than the source rectangle, with the same center point.
- [`CGRectIntersection(_:_:)`](cgrectintersection(____)~5a8eb6.md) — Returns the intersection of two rectangles.
- [`CGRectOffset(_:_:_:)`](cgrectoffset(______)~16d963.md) — Returns a rectangle with an origin that is offset from that of the source rectangle.
- [`CGRectStandardize(_:)`](cgrectstandardize(__)~334c14.md) — Returns a rectangle with a positive width and height.
- [`CGRectUnion(_:_:)`](cgrectunion(____)~dfe7cc.md) — Returns the smallest rectangle that contains the two source rectangles.
