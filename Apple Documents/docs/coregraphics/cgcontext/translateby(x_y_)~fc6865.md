---
title: "translateBy(x:y:)"
path: /documentation/coregraphics/cgcontext/translateby(x:y:)
url: https://developer.apple.com/documentation/coregraphics/cgcontext/translateby(x:y:)
kind: method
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# translateBy(x:y:)

*Instance Method*

Changes the origin of the user coordinate system in a context.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func translateBy(x tx: CGFloat, y ty: CGFloat)
```

## Parameters

- `tx`: The amount to displace the x-axis of the coordinate space, in units of the user space, of the specified context.
- `ty`: The amount to displace the y-axis of the coordinate space, in units of the user space, of the specified context.

## See Also

### Working with the Current Transformation Matrix

- [`ctm`](ctm.md) — Returns the current transformation matrix.
- [`rotate(by:)`](rotate(by_)~f161d3.md) — Rotates the user coordinate system in a context.
- [`scaleBy(x:y:)`](scaleby(x_y_)~8f54ab.md) — Changes the scale of the user coordinate system in a context.
- [`concatenate(_:)`](concatenate(__)~f31644.md) — Transforms the user coordinate system in a context using a specified matrix.
