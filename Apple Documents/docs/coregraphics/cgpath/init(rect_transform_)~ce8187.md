---
title: "init(rect:transform:)"
path: /documentation/coregraphics/cgpath/init(rect:transform:)
url: https://developer.apple.com/documentation/coregraphics/cgpath/init(rect:transform:)
kind: init
module: Core Graphics
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# init(rect:transform:)

*Initializer*

Create an immutable path of a rectangle.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
init(rect: CGRect, transform: UnsafePointer<CGAffineTransform>?)
```

## Parameters

- `rect`: The rectangle to add.
- `transform`: A pointer to an affine transformation matrix, or `NULL` if no transformation is needed. If specified, Core Graphics applies the transformation to the rectangle before it is added to the path.

## Return Value

A new, immutable path. You are responsible for releasing this object.

## Discussion

This is a convenience function that creates a path of an rectangle. Using this convenience function is more efficient than creating a mutable path and adding an rectangle to it.

Calling this function is equivalent to using [`CGRectGetMinX(_:)`](../cgrectgetminx(__)~fdcc04.md) and related functions to find the corners of the rectangle, then using the [`CGPathMoveToPoint`](../cgpathmovetopoint.md), [`CGPathAddLineToPoint`](../cgpathaddlinetopoint.md), and [`closeSubpath()`](../cgmutablepath/closesubpath().md) functions to draw the rectangle.

## See Also

### Creating Graphics Paths

- [`init(ellipseIn:transform:)`](init(ellipsein_transform_)~5b7004.md) — Create an immutable path of an ellipse.
- [`init(roundedRect:cornerWidth:cornerHeight:transform:)`](init(roundedrect_cornerwidth_cornerheight_transform_)~084c43.md) — Create an immutable path of a rounded rectangle.
