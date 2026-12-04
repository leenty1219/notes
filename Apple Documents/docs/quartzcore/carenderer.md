---
title: "CARenderer"
path: /documentation/quartzcore/carenderer
url: https://developer.apple.com/documentation/quartzcore/carenderer
kind: class
module: Core Animation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+"
---

# CARenderer

*Class*

A layer that allows an application to render a layer tree into a Core OpenGL context.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+

```swift
class CARenderer
```

## Overview

For real-time output you should use an instance of [`NSView`](../appkit/nsview.md) to host the layer-tree.

## Topics

### Creating a Renderer

- [`init(cglContext:options:)`](carenderer/init(cglcontext_options_)-1l3m2~99e83d.md) — Creates and returns a `CARenderer` instance with the render target specified by the Core OpenGL context. *(deprecated)*
- [`init(mtlTexture:options:)`](carenderer/init(mtltexture_options_)-1cr0b~4602c7.md) — Creates a layer renderer from a Metal texture.

### Getting the Rendered Layer

- [`layer`](carenderer/layer.md) — The root layer of the layer-tree the receiver should render.

### Determining Layer Bounds

- [`bounds`](carenderer/bounds.md) — The bounds of the receiver.

### Rendering a Frame

- [`beginFrame(atTime:timeStamp:)`](carenderer/beginframe(attime_timestamp_)~df8c39.md) — Begin rendering a frame at the specified time.
- [`updateBounds()`](carenderer/updatebounds().md) — Returns the bounds of the update region that contains all pixels that will be rendered by the current frame.
- [`addUpdate(_:)`](carenderer/addupdate(__)~03581c.md) — Adds the rectangle to the update region of the current frame.
- [`render()`](carenderer/render().md) — Render the update region of the current frame to the target context.
- [`nextFrameTime()`](carenderer/nextframetime().md) — Returns the time at which the next update should happen.
- [`endFrame()`](carenderer/endframe().md) — Release any data associated with the current frame.

### Instance Methods

- [`setDestination(_:)`](carenderer/setdestination(__)~f23f7a.md)

### Initializers

- [`init(CGLContext:options:)`](carenderer/init(cglcontext_options_)-6ywk8~2d36e5.md) *(deprecated)*
- [`init(MTLTexture:options:)`](carenderer/init(mtltexture_options_)-51l7q~859ff0.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Metal and OpenGL

- [`CAMetalLayer`](cametallayer.md) — A Core Animation layer that Metal can render into, typically displayed onscreen.
- [`CAMetalDrawable`](cametaldrawable.md) — A Metal drawable associated with a Core Animation layer.
- [`CAEAGLLayer`](caeagllayer.md) — A layer that supports drawing OpenGL content in iOS and tvOS applications. *(deprecated)*
- [`CAEDRMetadata`](caedrmetadata.md) — Metadata describing how extended dynamic range (EDR) values should be tone mapped.
- [`CAOpenGLLayer`](caopengllayer.md) — A layer that provides a layer suitable for rendering OpenGL content. *(deprecated)*
