---
title: "CGRectGetMidY(_:)"
path: /documentation/coregraphics/cgrectgetmidy(_:)
url: https://developer.apple.com/documentation/coregraphics/cgrectgetmidy(_:)
kind: func
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# CGRectGetMidY(_:)

*Function*

Returns the y-coordinate that establishes the center of the rectangle.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func CGRectGetMidY(_ rect: CGRect) -> CGFloat
```

## Parameters

- `rect`: The rectangle to examine.

## Return Value

The y-coordinate of the center of the specified rectangle.

## See Also

### Getting Min, Mid, and Max Values

- [`CGRectGetMinX(_:)`](cgrectgetminx(__)~fdcc04.md) — Returns the smallest value for the x-coordinate of the rectangle.
- [`CGRectGetMinY(_:)`](cgrectgetminy(__)~eb46d9.md) — Returns the smallest value for the y-coordinate of the rectangle.
- [`CGRectGetMidX(_:)`](cgrectgetmidx(__)~521aa1.md) — Returns the x- coordinate that establishes the center of a rectangle.
- [`CGRectGetMaxX(_:)`](cgrectgetmaxx(__)~cfb869.md) — Returns the largest value of the x-coordinate for the rectangle.
- [`CGRectGetMaxY(_:)`](cgrectgetmaxy(__)~c94329.md) — Returns the largest value for the y-coordinate of the rectangle.
