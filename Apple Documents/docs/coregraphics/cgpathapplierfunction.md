---
title: "CGPathApplierFunction"
path: /documentation/coregraphics/cgpathapplierfunction
url: https://developer.apple.com/documentation/coregraphics/cgpathapplierfunction
kind: typealias
module: Core Graphics
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CGPathApplierFunction

*Type Alias*

Defines a callback function that can view an element in a graphics path.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
typealias CGPathApplierFunction = (UnsafeMutableRawPointer?, UnsafePointer<CGPathElement>) -> Void
```

## Discussion

See also [`apply(info:function:)`](cgpath/apply(info_function_)~ac368e.md).

## See Also

### Applying a Function to the Elements of a Path

- [`apply(info:function:)`](cgpath/apply(info_function_)~ac368e.md) — For each element in a graphics path, calls a custom applier function.
- [`CGPathElement`](cgpathelement.md) — A data structure that provides information about a path element.
- [`CGPathElementType`](cgpathelementtype.md) — The type of element found in a path.
