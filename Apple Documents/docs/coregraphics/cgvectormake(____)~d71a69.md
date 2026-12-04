---
title: "CGVectorMake(_:_:)"
path: /documentation/coregraphics/cgvectormake(_:_:)
url: https://developer.apple.com/documentation/coregraphics/cgvectormake(_:_:)
kind: func
module: Core Graphics
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CGVectorMake(_:_:)

*Function*

Returns a vector with the specified dimension values.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CGVectorMake(_ dx: CGFloat, _ dy: CGFloat) -> CGVector
```

## Parameters

- `dx`: The x-coordinate of the vector to construct.
- `dy`: The y-coordinate of the vector to construct.

## Return Value

Returns a [`CGVector`](../corefoundation/cgvector.md) structure with the specified coordinates.

## See Also

### Creating a Geometric Primitive from Values

- [`CGPointMake(_:_:)`](cgpointmake(____)~362f9b.md) — Returns a point with the specified coordinates.
- [`CGRectMake(_:_:_:_:)`](cgrectmake(________)~403882.md) — Returns a rectangle with the specified coordinate and size values.
- [`CGSizeMake(_:_:)`](cgsizemake(____)~50fd19.md) — Returns a size with the specified dimension values.
