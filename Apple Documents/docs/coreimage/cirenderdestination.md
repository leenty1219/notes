---
title: "CIRenderDestination"
path: /documentation/coreimage/cirenderdestination
url: https://developer.apple.com/documentation/coreimage/cirenderdestination
kind: class
module: Core Image
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+"
---

# CIRenderDestination

*Class*

A specification for configuring all attributes of a render task’s destination and issuing asynchronous render tasks.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+

```swift
class CIRenderDestination
```

## Overview

The `CIRenderDestination` class provides an API for specifying a render task destination’s properties, such as buffer format, alpha mode, clamping behavior, blending, and color space, properties formerly tied to [`CIContext`](cicontext.md).

You can create a `CIRenderDestination` object for each surface or buffer to which you must render. You can also render multiple times to a single destination with different settings such as colorspace and blend mode by mutating a single `CIRenderDestination` object between renders.

Renders issued to a `CIRenderDestination` return to the caller as soon as the CPU has issued the task, rather than after the GPU has performed the task, so you can start render tasks on subsequent frames without waiting for previous renders to finish. If the render fails, a [`CIRenderTask`](cirendertask.md) will return immediately.

## Topics

### Creating a Render Destination

- [`init(pixelBuffer:)`](cirenderdestination/init(pixelbuffer_)~baad67.md) — Creates a render destination based on a Core Video pixel buffer.
- [`init(ioSurface:)`](cirenderdestination/init(iosurface_)-1hfcq~7175b9.md) — Creates a render destination based on an `IOSurface` object.
- [`init(mtlTexture:commandBuffer:)`](cirenderdestination/init(mtltexture_commandbuffer_)-2iu5i~b783a2.md) — Creates a render destination based on a Metal texture.
- [`init(width:height:pixelFormat:commandBuffer:mtlTextureProvider:)`](cirenderdestination/init(width_height_pixelformat_commandbuffer_mtltextureprovider_)~a0fc0f.md) — Creates a render destination based on a Metal texture with specified pixel format.
- [`init(glTexture:target:width:height:)`](cirenderdestination/init(gltexture_target_width_height_)-9ci8e~42d523.md) — Creates a render destination based on an OpenGL texture.
- [`init(bitmapData:width:height:bytesPerRow:format:)`](cirenderdestination/init(bitmapdata_width_height_bytesperrow_format_)~536f5c.md) — Creates a render destination based on a client-managed buffer.

### Customizing Rendering

- [`alphaMode`](cirenderdestination/alphamode.md) — The render destination’s representation of alpha (transparency) values.
- [`CIRenderDestinationAlphaMode`](cirenderdestinationalphamode.md) — Different ways of representing alpha.
- [`blendKernel`](cirenderdestination/blendkernel.md) — The destination’s blend kernel.
- [`blendsInDestinationColorSpace`](cirenderdestination/blendsindestinationcolorspace.md) — Indicator of whether to blend in the destination’s color space.
- [`colorSpace`](cirenderdestination/colorspace.md) — The destination’s color space.
- [`width`](cirenderdestination/width.md) — The render destination’s row width.
- [`height`](cirenderdestination/height.md) — The render destination’s buffer height.
- [`isClamped`](cirenderdestination/isclamped.md) — Indicator of whether or not the destination clamps.
- [`isDithered`](cirenderdestination/isdithered.md) — Indicator of whether or not the destination dithers.
- [`isFlipped`](cirenderdestination/isflipped.md) — Indicator of whether the destination is flipped.

### Initializers

- [`init(GLTexture:target:width:height:)`](cirenderdestination/init(gltexture_target_width_height_)-6dbtl~57e976.md)
- [`init(IOSurface:)`](cirenderdestination/init(iosurface_)-5t5jd~ddcf59.md)
- [`init(MTLTexture:commandBuffer:)`](cirenderdestination/init(mtltexture_commandbuffer_)-5iasd~69bb21.md)

### Instance Properties

- [`captureTraceURL`](cirenderdestination/capturetraceurl.md) — Tell the next render using this destination to capture a Metal trace.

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

### Custom Render Destination

- [Generating an animation with a Core Image Render Destination](generating-an-animation-with-a-core-image-render-destination.md) — Animate a filtered image to a Metal view in a SwiftUI app using a Core Image Render Destination.
- [`CIRenderInfo`](cirenderinfo.md) — An encapsulation of a render task’s timing, passes, and pixels processed.
- [`CIRenderTask`](cirendertask.md) — A single render task.
- [`CIRenderDestinationAlphaMode`](cirenderdestinationalphamode.md) — Different ways of representing alpha.
