---
title: "MKMapRectDivide(_:_:_:_:_:)"
path: /documentation/mapkit/mkmaprectdivide(_:_:_:_:_:)
url: https://developer.apple.com/documentation/mapkit/mkmaprectdivide(_:_:_:_:_:)
kind: func
module: MapKit
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 2.0+"
---

# MKMapRectDivide(_:_:_:_:_:)

*Function*

Divides the specified rectangle into two smaller rectangles.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 2.0+

```swift
func MKMapRectDivide(_ rect: MKMapRect, _ slice: UnsafeMutablePointer<MKMapRect>, _ remainder: UnsafeMutablePointer<MKMapRect>, _ amount: Double, _ edge: CGRectEdge)
```

## Parameters

- `rect`: The rectangle to divide.
- `slice`: On input, a pointer to a map rectangle. On output, this parameter contains the portion of `rect` that the method removes.
- `remainder`: On input, a pointer to a map rectangle. On output, this parameter contains the remaining portion of `rect` that the method doesn’t remove.
- `amount`: The amount of `rect` to remove along the specified edge. If this value is negative, the system sets it to `0`.
- `edge`: The edge from which to remove the specified amount.

## See Also

### Modifying the rectangle

- [`union(_:)`](mkmaprect/union(__)~601923.md) — Returns a rectangle that represents the union of two rectangles.
- [`intersection(_:)`](mkmaprect/intersection(__)~702b8e.md) — Returns the rectangle that represents the intersection of two rectangles.
- [`insetBy(dx:dy:)`](mkmaprect/insetby(dx_dy_)~5084ca.md) — Returns the specified rectangle with an inset by the specified amounts.
- [`offsetBy(dx:dy:)`](mkmaprect/offsetby(dx_dy_)~360d0e.md) — Returns a rectangle with an origin point that shifts by the specified amount.
