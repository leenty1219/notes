---
title: "CGPathElementType"
path: /documentation/coregraphics/cgpathelementtype
url: https://developer.apple.com/documentation/coregraphics/cgpathelementtype
kind: enum
module: Core Graphics
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CGPathElementType

*Enumeration*

The type of element found in a path.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
enum CGPathElementType
```

## Overview

For more information about paths, see [`CGPath`](cgpath.md).

## Topics

### Constants

- [`CGPathElementType.moveToPoint`](cgpathelementtype/movetopoint.md) — The path element that starts a new subpath.
- [`CGPathElementType.addLineToPoint`](cgpathelementtype/addlinetopoint.md) — The path element that adds a line from the current point to a new point.
- [`CGPathElementType.addQuadCurveToPoint`](cgpathelementtype/addquadcurvetopoint.md) — The path element that adds a quadratic curve from the current point to the specified point.
- [`CGPathElementType.addCurveToPoint`](cgpathelementtype/addcurvetopoint.md) — The path element that adds a cubic curve from the current point to the specified point.
- [`CGPathElementType.closeSubpath`](cgpathelementtype/closesubpath.md) — The path element that closes and completes a subpath. The element does not contain any points. See the function [`closeSubpath()`](cgmutablepath/closesubpath().md).

### Initializers

- [`init(rawValue:)`](cgpathelementtype/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Applying a Function to the Elements of a Path

- [`apply(info:function:)`](cgpath/apply(info_function_)~ac368e.md) — For each element in a graphics path, calls a custom applier function.
- [`CGPathApplierFunction`](cgpathapplierfunction.md) — Defines a callback function that can view an element in a graphics path.
- [`CGPathElement`](cgpathelement.md) — A data structure that provides information about a path element.
