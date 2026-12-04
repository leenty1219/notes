---
title: "concatenate(_:)"
path: /documentation/coregraphics/cgcontext/concatenate(_:)
url: https://developer.apple.com/documentation/coregraphics/cgcontext/concatenate(_:)
kind: method
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# concatenate(_:)

*Instance Method*

Transforms the user coordinate system in a context using a specified matrix.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func concatenate(_ transform: CGAffineTransform)
```

## Parameters

- `transform`: The transformation matrix to apply to the specified context’s current transformation matrix.

## Discussion

When you call this function, it concatenates (that is, it combines) two matrices, by multiplying them together. The order in which matrices are concatenated is important, as the operations are not commutative. The resulting CTM in the context is:   `CTMnew = transform * CTMcontext.`

## See Also

### Working with the Current Transformation Matrix

- [`ctm`](ctm.md) — Returns the current transformation matrix.
- [`rotate(by:)`](rotate(by_)~f161d3.md) — Rotates the user coordinate system in a context.
- [`scaleBy(x:y:)`](scaleby(x_y_)~8f54ab.md) — Changes the scale of the user coordinate system in a context.
- [`translateBy(x:y:)`](translateby(x_y_)~fc6865.md) — Changes the origin of the user coordinate system in a context.
