---
title: "CAOpenGLLayer"
path: /documentation/quartzcore/caopengllayer
url: https://developer.apple.com/documentation/quartzcore/caopengllayer
kind: class
module: Core Animation
platforms: "Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.5+ (deprecated 10.14)"
---

# CAOpenGLLayer

*Class*

A layer that provides a layer suitable for rendering OpenGL content.

**Availability:** Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.5+ (deprecated 10.14)

```swift
class CAOpenGLLayer
```

## Overview

To provide OpenGL content you subclass `CAOpenGLLayer` and override [`draw(inCGLContext:pixelFormat:forLayerTime:displayTime:)`](caopengllayer/draw(incglcontext_pixelformat_forlayertime_displaytime_)~f20fb9.md). You can specify that the OpenGL content is static by setting the [`isAsynchronous`](caopengllayer/isasynchronous.md) property to [`false`](../swift/false.md).

## Topics

### Determining Layer Properties

- [`colorspace`](caopengllayer/colorspace.md) — The layer’s colorspace in Core Graphics. *(deprecated)*
- [`wantsExtendedDynamicRangeContent`](caopengllayer/wantsextendeddynamicrangecontent.md) — Tells whether or not the layer supports content with extended dynamic range. *(deprecated)*

### Drawing Layer Content

- [`isAsynchronous`](caopengllayer/isasynchronous.md) — Determines when the contents of the layer are updated. *(deprecated)*
- [`canDraw(inCGLContext:pixelFormat:forLayerTime:displayTime:)`](caopengllayer/candraw(incglcontext_pixelformat_forlayertime_displaytime_)~181c94.md) — Returns whether the receiver should draw OpenGL content for the specified time. *(deprecated)*
- [`draw(inCGLContext:pixelFormat:forLayerTime:displayTime:)`](caopengllayer/draw(incglcontext_pixelformat_forlayertime_displaytime_)~f20fb9.md) — Draws the OpenGL content for the specified time. *(deprecated)*

### Managing Pixel Format

- [`copyCGLPixelFormat(forDisplayMask:)`](caopengllayer/copycglpixelformat(fordisplaymask_)~54d81f.md) — Returns the OpenGL pixel format suitable for rendering to the set of displays specified by the display mask. *(deprecated)*
- [`releaseCGLPixelFormat(_:)`](caopengllayer/releasecglpixelformat(__)~82e862.md) — Releases the specified OpenGL pixel format object. *(deprecated)*

### Managing the Rendering Context

- [`copyCGLContext(forPixelFormat:)`](caopengllayer/copycglcontext(forpixelformat_)~3c5a2b.md) — Returns the rendering context the receiver requires for the specified pixel format. *(deprecated)*
- [`releaseCGLContext(_:)`](caopengllayer/releasecglcontext(__)~724fda.md) — Releases the specified rendering context. *(deprecated)*

## Relationships

### Inherits From

- [`CALayer`](calayer.md) — An object that manages image-based content and allows you to perform animations on that content.

### Conforms To

- [`CAMediaTiming`](camediatiming.md) — Methods that model a hierarchical timing system, allowing objects to map time between their parent and local time.
- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Metal and OpenGL

- [`CAMetalLayer`](cametallayer.md) — A Core Animation layer that Metal can render into, typically displayed onscreen.
- [`CAMetalDrawable`](cametaldrawable.md) — A Metal drawable associated with a Core Animation layer.
- [`CAEAGLLayer`](caeagllayer.md) — A layer that supports drawing OpenGL content in iOS and tvOS applications. *(deprecated)*
- [`CAEDRMetadata`](caedrmetadata.md) — Metadata describing how extended dynamic range (EDR) values should be tone mapped.
- [`CARenderer`](carenderer.md) — A layer that allows an application to render a layer tree into a Core OpenGL context.
