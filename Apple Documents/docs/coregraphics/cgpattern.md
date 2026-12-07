---
title: "CGPattern"
path: /documentation/coregraphics/cgpattern
url: https://developer.apple.com/documentation/coregraphics/cgpattern
kind: class
module: Core Graphics
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CGPattern

*Class*

A 2D pattern to be used for drawing graphics paths.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
class CGPattern
```

## Overview

Core Graphics tiles the pattern cell for you, based on parameters you specify when you call [`init(info:bounds:matrix:xStep:yStep:tiling:isColored:callbacks:)`](cgpattern/init(info_bounds_matrix_xstep_ystep_tiling_iscolored_callbacks_)~7dee3c.md).

To create a dashed line, see [`CGContextSetLineDash`](cgcontextsetlinedash.md).

## Topics

### Creating a Pattern

- [`init(info:bounds:matrix:xStep:yStep:tiling:isColored:callbacks:)`](cgpattern/init(info_bounds_matrix_xstep_ystep_tiling_iscolored_callbacks_)~7dee3c.md) — Creates a pattern object.

### Callbacks

- [`CGPatternCallbacks`](cgpatterncallbacks.md) — A structure that holds a version and two callback functions for drawing a custom pattern.
- [`CGPatternDrawPatternCallback`](cgpatterndrawpatterncallback.md) — Draws a pattern cell.
- [`CGPatternReleaseInfoCallback`](cgpatternreleaseinfocallback.md) — Release private data or resources associated with the pattern.

### Constants

- [`CGPatternTiling`](cgpatterntiling.md) — Different methods for rendering a tiled pattern.

### Working with Core Foundation Types

- [`typeID`](cgpattern/typeid.md) — Returns the type identifier for Core Graphics patterns.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.

## See Also

### Related Documentation

- [Quartz 2D Programming Guide](https://developer.apple.com/library/archive/documentation/GraphicsImaging/Conceptual/drawingwithquartz2d/Introduction/Introduction.html#//apple_ref/doc/uid/TP30001066)

### Utility and Support Classes

- [`CGDataConsumer`](cgdataconsumer.md) — An abstraction for data-writing tasks that eliminates the need to manage a raw memory buffer.
- [`CGDataProvider`](cgdataprovider.md) — An abstraction for data-reading tasks that eliminates the need to manage a raw memory buffer.
- [`CGShading`](cgshading.md) — A definition for a smooth transition between colors, controlled by a custom function you provide, for drawing radial and axial gradient fills.
- [`CGGradient`](cggradient.md) — A definition for a smooth transition between colors for drawing radial and axial gradient fills.
- [`CGFunction`](cgfunction.md) — A general facility for defining and using callback functions.
