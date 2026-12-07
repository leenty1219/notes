---
title: "ctm"
path: /documentation/coregraphics/cgcontext/ctm
url: https://developer.apple.com/documentation/coregraphics/cgcontext/ctm
kind: property
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# ctm

*Instance Property*

Returns the current transformation matrix.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var ctm: CGAffineTransform { get }
```

## See Also

### Working with the Current Transformation Matrix

- [`rotate(by:)`](rotate(by_)~f161d3.md) — Rotates the user coordinate system in a context.
- [`scaleBy(x:y:)`](scaleby(x_y_)~8f54ab.md) — Changes the scale of the user coordinate system in a context.
- [`translateBy(x:y:)`](translateby(x_y_)~fc6865.md) — Changes the origin of the user coordinate system in a context.
- [`concatenate(_:)`](concatenate(__)~f31644.md) — Transforms the user coordinate system in a context using a specified matrix.
