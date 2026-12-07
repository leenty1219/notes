---
title: "CGPathElement"
path: /documentation/coregraphics/cgpathelement
url: https://developer.apple.com/documentation/coregraphics/cgpathelement
kind: struct
module: Core Graphics
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CGPathElement

*Structure*

A data structure that provides information about a path element.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct CGPathElement
```

## Topics

### Initializers

- [`init(type:points:)`](cgpathelement/init(type_points_)~986f76.md)

### Instance Properties

- [`points`](cgpathelement/points.md) — An array of one or more points that serve as arguments.
- [`type`](cgpathelement/type.md) — An element type (or operation).

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)

## See Also

### Applying a Function to the Elements of a Path

- [`apply(info:function:)`](cgpath/apply(info_function_)~ac368e.md) — For each element in a graphics path, calls a custom applier function.
- [`CGPathApplierFunction`](cgpathapplierfunction.md) — Defines a callback function that can view an element in a graphics path.
- [`CGPathElementType`](cgpathelementtype.md) — The type of element found in a path.
