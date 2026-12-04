---
title: "intersection(_:)"
path: /documentation/mapkit/mkmaprect/intersection(_:)
url: https://developer.apple.com/documentation/mapkit/mkmaprect/intersection(_:)
kind: method
module: MapKit
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 2.0+"
---

# intersection(_:)

*Instance Method*

Returns the rectangle that represents the intersection of two rectangles.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 2.0+

```swift
func intersection(_ rect2: MKMapRect) -> MKMapRect
```

## Parameters

- `rect2`: The second rectangle.

## Return Value

The rectangle representing the intersection of the two rectangles, or [`null`](null.md) if there’s no intersection.

## See Also

### Modifying the rectangle

- [`union(_:)`](union(__)~601923.md) — Returns a rectangle that represents the union of two rectangles.
- [`insetBy(dx:dy:)`](insetby(dx_dy_)~5084ca.md) — Returns the specified rectangle with an inset by the specified amounts.
- [`offsetBy(dx:dy:)`](offsetby(dx_dy_)~360d0e.md) — Returns a rectangle with an origin point that shifts by the specified amount.
- [`MKMapRectDivide(_:_:_:_:_:)`](../mkmaprectdivide(__________)~21df06.md) — Divides the specified rectangle into two smaller rectangles.
