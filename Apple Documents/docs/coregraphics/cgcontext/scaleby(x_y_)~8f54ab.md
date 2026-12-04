---
title: "scaleBy(x:y:)"
path: /documentation/coregraphics/cgcontext/scaleby(x:y:)
url: https://developer.apple.com/documentation/coregraphics/cgcontext/scaleby(x:y:)
kind: method
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# scaleBy(x:y:)

*Instance Method*

Changes the scale of the user coordinate system in a context.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func scaleBy(x sx: CGFloat, y sy: CGFloat)
```

## Parameters

- `sx`: The factor by which to scale the x-axis of the coordinate space of the specified context.
- `sy`: The factor by which to scale the y-axis of the coordinate space of the specified context.

## See Also

### Working with the Current Transformation Matrix

- [`ctm`](ctm.md) — Returns the current transformation matrix.
- [`rotate(by:)`](rotate(by_)~f161d3.md) — Rotates the user coordinate system in a context.
- [`translateBy(x:y:)`](translateby(x_y_)~fc6865.md) — Changes the origin of the user coordinate system in a context.
- [`concatenate(_:)`](concatenate(__)~f31644.md) — Transforms the user coordinate system in a context using a specified matrix.
