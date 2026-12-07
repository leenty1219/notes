---
title: "insetBy(dx:dy:)"
path: /documentation/mapkit/mkmaprect/insetby(dx:dy:)
url: https://developer.apple.com/documentation/mapkit/mkmaprect/insetby(dx:dy:)
kind: method
module: MapKit
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 2.0+"
---

# insetBy(dx:dy:)

*Instance Method*

Returns the specified rectangle with an inset by the specified amounts.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 2.0+

```swift
func insetBy(dx: Double, dy: Double) -> MKMapRect
```

## Parameters

- `dx`: The amount (in map points) to subtract from both sides along the x-axis.
- `dy`: The amount (in map points) to subtract from both sides along the x-axis.

## Return Value

The inset rectangle. If the original rectangle was null, that rectangle is returned instead.

## See Also

### Modifying the rectangle

- [`union(_:)`](union(__)~601923.md) — Returns a rectangle that represents the union of two rectangles.
- [`intersection(_:)`](intersection(__)~702b8e.md) — Returns the rectangle that represents the intersection of two rectangles.
- [`offsetBy(dx:dy:)`](offsetby(dx_dy_)~360d0e.md) — Returns a rectangle with an origin point that shifts by the specified amount.
- [`MKMapRectDivide(_:_:_:_:_:)`](../mkmaprectdivide(__________)~21df06.md) — Divides the specified rectangle into two smaller rectangles.
