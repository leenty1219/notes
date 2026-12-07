---
title: "CGLayer"
path: /documentation/coregraphics/cglayer
url: https://developer.apple.com/documentation/coregraphics/cglayer
kind: class
module: Core Graphics
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CGLayer

*Class*

An offscreen context for reusing content drawn with Core Graphics.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
class CGLayer
```

## Topics

### Creating Layer Objects

- [`init(_:size:auxiliaryInfo:)`](cglayer/init(__size_auxiliaryinfo_)~1fac5b.md) — Creates a layer object that is associated with a graphics context.

### Examining a Layer

- [`context`](cglayer/context.md) — Returns the graphics context associated with a layer object.
- [`size`](cglayer/size.md) — Returns the width and height of a layer object.

### Working with Core Foundation Types

- [`typeID`](cglayer/typeid.md) — Returns the unique type identifier used for [`CGLayer`](cglayer.md) objects.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.

## See Also

### 2D Drawing

- [`CGContext`](cgcontext.md) — A Quartz 2D drawing environment.
- [`CGImage`](cgimage.md) — A bitmap image or image mask.
- [`CGPath`](cgpath.md) — An immutable graphics path: a mathematical description of shapes or lines to be drawn in a graphics context.
- [`CGMutablePath`](cgmutablepath.md) — A mutable graphics path: a mathematical description of shapes or lines to be drawn in a graphics context.
