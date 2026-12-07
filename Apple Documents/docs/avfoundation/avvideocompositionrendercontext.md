---
title: "AVVideoCompositionRenderContext"
path: /documentation/avfoundation/avvideocompositionrendercontext
url: https://developer.apple.com/documentation/avfoundation/avvideocompositionrendercontext
kind: class
module: AVFoundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+"
---

# AVVideoCompositionRenderContext

*Class*

An object that defines the context in which custom compositors render pixel buffers.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+

```swift
class AVVideoCompositionRenderContext
```

## Overview

A render context provides size and scaling information and offers a service for efficiently providing pixel buffers from a managed pool of buffers.

## Topics

### Creating the pixel buffer

- [`newPixelBuffer()`](avvideocompositionrendercontext/newpixelbuffer().md) — Returns a pixel buffer to use for rendering. *(deprecated)*
- [`makeMutablePixelBuffer()`](avvideocompositionrendercontext/makemutablepixelbuffer().md) — Vends a CVMutablePixelBuffer to use for rendering. The buffer will have its kCVImageBufferCleanApertureKey and kCVImageBufferPixelAspectRatioKey attachments set to match the current composition processor properties.

### Getting the render settings

- [`videoComposition`](avvideocompositionrendercontext/videocomposition.md) — The video composition being rendered.
- [`highQualityRendering`](avvideocompositionrendercontext/highqualityrendering.md) — The rendering quality to use.
- [`renderScale`](avvideocompositionrendercontext/renderscale.md) — A scaling ratio that is applied when rendering frames.
- [`renderTransform`](avvideocompositionrendercontext/rendertransform.md) — A transform to apply to the source image.
- [`size`](avvideocompositionrendercontext/size.md) — The width and height for the rendering frames.

### Getting pixel and edge width information

- [`edgeWidths`](avvideocompositionrendercontext/edgewidths.md) — The width of the edge processing region on the left, top, right, and bottom edges, in pixels.
- [`AVEdgeWidths`](avedgewidths.md) — A structure that defines edge processing region widths.
- [`pixelAspectRatio`](avvideocompositionrendercontext/pixelaspectratio.md) — The pixel aspect ratio for rendered frames.
- [`AVPixelAspectRatio`](avpixelaspectratio.md) — A structure that defines a pixel aspect ratio for a rendering context.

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
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Observing render context changes

- [`renderContextChanged(_:)`](avvideocompositing/rendercontextchanged(__)~f23bf2.md) — Tells the compositor that the composition changed render contexts.
