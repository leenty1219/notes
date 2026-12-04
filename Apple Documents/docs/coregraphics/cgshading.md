---
title: "CGShading"
path: /documentation/coregraphics/cgshading
url: https://developer.apple.com/documentation/coregraphics/cgshading
kind: class
module: Core Graphics
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CGShading

*Class*

A definition for a smooth transition between colors, controlled by a custom function you provide, for drawing radial and axial gradient fills.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
class CGShading
```

## Overview

Shading means to fill using a smooth transition between colors across an area. You create a shading using a custom function with a [`CGFunction`](cgfunction.md) instance. To paint with a Core Graphics shading, you call [`drawShading(_:)`](cgcontext/drawshading(__)~46ee00.md). This function fills the current clipping path using the specified color gradient, calling your parametric function repeatedly as it draws.

An alternative to using a `CGShading` instance is to use the [`CGGradient`](cggradient.md) type. For applications that run in macOS 10.5 and later, `CGGradient` objects are much simpler to use.

## Topics

### Creating Shading Objects

- [`init(axialSpace:start:end:function:extendStart:extendEnd:)`](cgshading/init(axialspace_start_end_function_extendstart_extendend_)~c909b0.md) — Creates a shading object to use for axial shading.
- [`init(radialSpace:start:startRadius:end:endRadius:function:extendStart:extendEnd:)`](cgshading/init(radialspace_start_startradius_end_endradius_function_extendstart_extendend_)~5b5db5.md) — Creates a shading object to use for radial shading.

### Working with Core Foundation Types

- [`typeID`](cgshading/typeid.md) — Returns the Core Foundation type identifier for Core Graphics shading objects.

### Initializers

- [`init(axialHeadroom:space:start:end:function:extendStart:extendEnd:)`](cgshading/init(axialheadroom_space_start_end_function_extendstart_extendend_)~1b36fe.md)
- [`init(radialHeadroom:space:start:startRadius:end:endRadius:function:extendStart:extendEnd:)`](cgshading/init(radialheadroom_space_start_startradius_end_endradius_function_extendstart_extendend_)~8454e5.md)

### Instance Properties

- [`contentHeadroom`](cgshading/contentheadroom.md)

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
- [`CGGradient`](cggradient.md) — A definition for a smooth transition between colors for drawing radial and axial gradient fills.
- [`CGFunction`](cgfunction.md) — A general facility for defining and using callback functions.
- [`CGPattern`](cgpattern.md) — A 2D pattern to be used for drawing graphics paths.
