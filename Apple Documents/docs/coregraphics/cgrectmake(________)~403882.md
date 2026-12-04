---
title: "CGRectMake(_:_:_:_:)"
path: /documentation/coregraphics/cgrectmake(_:_:_:_:)
url: https://developer.apple.com/documentation/coregraphics/cgrectmake(_:_:_:_:)
kind: func
module: Core Graphics
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CGRectMake(_:_:_:_:)

*Function*

Returns a rectangle with the specified coordinate and size values.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CGRectMake(_ x: CGFloat, _ y: CGFloat, _ width: CGFloat, _ height: CGFloat) -> CGRect
```

## Parameters

- `x`: The x-coordinate of the rectangle’s origin point.
- `y`: The y-coordinate of the rectangle’s origin point.
- `width`: The width of the rectangle.
- `height`: The height of the rectangle.

## Return Value

A rectangle with the specified location and dimensions.

## See Also

### Creating a Geometric Primitive from Values

- [`CGPointMake(_:_:)`](cgpointmake(____)~362f9b.md) — Returns a point with the specified coordinates.
- [`CGSizeMake(_:_:)`](cgsizemake(____)~50fd19.md) — Returns a size with the specified dimension values.
- [`CGVectorMake(_:_:)`](cgvectormake(____)~d71a69.md) — Returns a vector with the specified dimension values.
