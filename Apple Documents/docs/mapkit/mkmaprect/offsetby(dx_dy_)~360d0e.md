---
title: "offsetBy(dx:dy:)"
path: /documentation/mapkit/mkmaprect/offsetby(dx:dy:)
url: https://developer.apple.com/documentation/mapkit/mkmaprect/offsetby(dx:dy:)
kind: method
module: MapKit
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 2.0+"
---

# offsetBy(dx:dy:)

*Instance Method*

Returns a rectangle with an origin point that shifts by the specified amount.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 2.0+

```swift
func offsetBy(dx: Double, dy: Double) -> MKMapRect
```

## Parameters

- `dx`: The amount (in map points) to shift the x-coordinate of the origin point.
- `dy`: The amount (in map points) to shift the x-coordinate of the origin point.

## Return Value

The offset rectangle. If the original rectangle is `null`, that rectangle returns instead.

## See Also

### Modifying the rectangle

- [`union(_:)`](union(__)~601923.md) — Returns a rectangle that represents the union of two rectangles.
- [`intersection(_:)`](intersection(__)~702b8e.md) — Returns the rectangle that represents the intersection of two rectangles.
- [`insetBy(dx:dy:)`](insetby(dx_dy_)~5084ca.md) — Returns the specified rectangle with an inset by the specified amounts.
- [`MKMapRectDivide(_:_:_:_:_:)`](../mkmaprectdivide(__________)~21df06.md) — Divides the specified rectangle into two smaller rectangles.
