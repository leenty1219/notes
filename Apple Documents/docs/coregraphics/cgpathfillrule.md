---
title: "CGPathFillRule"
path: /documentation/coregraphics/cgpathfillrule
url: https://developer.apple.com/documentation/coregraphics/cgpathfillrule
kind: enum
module: Core Graphics
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 7.0+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CGPathFillRule

*Enumeration*

Rules for determining which regions are interior to a path, used by the [`fillPath(using:)`](cgcontext/fillpath(using_)~fdc08a.md) and [`clip(using:)`](cgcontext/clip(using_)~38d95c.md) methods.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 7.0+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
enum CGPathFillRule
```

## Overview

When filling a path, regions that a fill rule defines as interior to the path are painted. When clipping with a path, regions interior to the path remain visible after clipping.

## Topics

### Enumeration Cases

- [`CGPathFillRule.evenOdd`](cgpathfillrule/evenodd.md) — A rule that considers a region to be interior to a path based on the number of times it is enclosed by path elements.
- [`CGPathFillRule.winding`](cgpathfillrule/winding.md) — A rule that considers a region to be interior to a path if the winding number for that region is nonzero.

## Relationships

### Conforms To

- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.

## See Also

### Constants

- [`CGTextEncoding`](cgtextencoding.md) — Text encodings for fonts.
